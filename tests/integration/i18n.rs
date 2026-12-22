use crate::common::{json_body, make_client};

use rocket::http::{ContentType, Status};
use rocket::local::blocking::Client;
use serde_json::{json, Value};
use serial_test::serial;

fn sample_i18n() -> Value {
    json!({
        "alpha": {
            "one": {
                "hello": {"en": "Hello", "fr": "Bonjour"},
                "bye": {"en": "Bye"}
            },
            "two": {"only_fr": {"fr": "Seulement"}}
        },
        "beta": {"one": {"hello": {"en": "Hi", "es": "Hola"}}}
    })
}

fn post_i18n(client: &Client, i18n: &Value) {
    let response = client
        .post("/api/i18n")
        .header(ContentType::JSON)
        .body(i18n.to_string())
        .dispatch();
    assert_eq!(response.status(), Status::Ok);
    assert_eq!(json_body(response)["is_good"], true);
}

fn client_with_sample() -> Client {
    let client = make_client();
    post_i18n(&client, &sample_i18n());
    client
}

fn set_languages(client: &Client, languages: &str) {
    let response = client
        .post(format!("/api/settings/languages/{}", languages))
        .dispatch();
    assert_eq!(response.status(), Status::Ok);
}

/// i18n with malformed entries at term, subtype and type level, alongside one good term
fn post_malformed_i18n(client: &Client) {
    let i18n = json!({
        "good": {"sub": {
            "term": {"en": "Hello", "fr": "Bonjour"},
            "bad_term": "not an object"
        }},
        "bad_subtype": {"sub": "not an object"},
        "bad_type": 7
    });
    post_i18n(client, &i18n);
}

fn get_json(client: &Client, path: &str) -> Value {
    let response = client.get(path).dispatch();
    assert_eq!(response.status(), Status::Ok, "GET {}", path);
    json_body(response)
}

#[test]
#[serial]
fn malformed_entries_are_skipped() {
    let client = make_client();
    post_malformed_i18n(&client);
    let flat = get_json(&client, "/api/i18n/flat");
    assert_eq!(flat["good:sub:term"], "Hello");
    assert!(flat.get("good:sub:bad_term").is_none());
    assert_eq!(flat.as_object().unwrap().len(), 1);
    let negotiated = get_json(&client, "/api/i18n/negotiated");
    assert_eq!(negotiated["good"]["sub"]["term"]["translation"], "Hello");
    let mut used: Vec<String> = serde_json::from_value(get_json(&client, "/api/i18n/used-languages")).unwrap();
    used.sort();
    assert_eq!(used, vec!["en", "fr"]);
    let untranslated = get_json(&client, "/api/i18n/untranslated/fr");
    assert!(!untranslated.as_array().unwrap().contains(&json!("good:sub:term")));
}

#[test]
#[serial]
fn non_object_root_is_an_error() {
    let client = make_client();
    client
        .post("/api/i18n")
        .header(ContentType::JSON)
        .body("[1,2]")
        .dispatch();
    for path in ["flat", "negotiated", "used-languages", "untranslated/fr"] {
        let response = client.get(format!("/api/i18n/{}", path)).dispatch();
        assert_ne!(response.status(), Status::Ok, "{}", path);
    }
}

fn sorted_strings(value: Value) -> Vec<String> {
    let mut strings: Vec<String> = serde_json::from_value(value).expect("array of strings");
    strings.sort();
    strings
}

#[test]
#[serial]
fn post_then_raw_round_trip() {
    let client = client_with_sample();
    assert_eq!(get_json(&client, "/api/i18n/raw"), sample_i18n());
    post_i18n(&client, &json!({"gamma": {"x": {"y": {"en": "Y"}}}}));
    assert_eq!(
        get_json(&client, "/api/i18n/raw"),
        json!({"gamma": {"x": {"y": {"en": "Y"}}}})
    );
}

#[test]
#[serial]
fn post_rejects_non_json() {
    let client = client_with_sample();
    let wrong_type = client
        .post("/api/i18n")
        .header(ContentType::Plain)
        .body(sample_i18n().to_string())
        .dispatch();
    assert_ne!(wrong_type.status(), Status::Ok);
    let bad_body = client
        .post("/api/i18n")
        .header(ContentType::JSON)
        .body("{not json")
        .dispatch();
    assert_ne!(bad_body.status(), Status::Ok);
    assert_eq!(get_json(&client, "/api/i18n/raw"), sample_i18n());
}

#[test]
#[serial]
fn raw_serves_default_i18n() {
    let client = make_client();
    let raw = get_json(&client, "/api/i18n/raw");
    assert!(raw["components"].is_object());
}

#[test]
#[serial]
fn flat_uses_language_preferences() {
    let client = client_with_sample();
    assert_eq!(
        get_json(&client, "/api/i18n/flat"),
        json!({
            "alpha:one:hello": "Hello",
            "alpha:one:bye": "Bye",
            "beta:one:hello": "Hi"
        })
    );
    set_languages(&client, "fr/en");
    assert_eq!(
        get_json(&client, "/api/i18n/flat"),
        json!({
            "alpha:one:hello": "Bonjour",
            "alpha:one:bye": "Bye",
            "alpha:two:only_fr": "Seulement",
            "beta:one:hello": "Hi"
        })
    );
}

#[test]
#[serial]
fn flat_and_negotiated_fall_back_to_english_when_not_in_languages() {
    let client = client_with_sample();
    set_languages(&client, "fr");
    assert_eq!(
        get_json(&client, "/api/i18n/flat"),
        json!({
            "alpha:one:hello": "Bonjour",
            "alpha:one:bye": "Bye",
            "alpha:two:only_fr": "Seulement",
            "beta:one:hello": "Hi"
        })
    );
    let negotiated = get_json(&client, "/api/i18n/negotiated");
    assert_eq!(negotiated["alpha"]["one"]["hello"]["translation"], "Bonjour");
    assert_eq!(negotiated["alpha"]["one"]["bye"]["translation"], "Bye");
    assert_eq!(negotiated["beta"]["one"]["hello"]["translation"], "Hi");
    set_languages(&client, "es/fr");
    let flat = get_json(&client, "/api/i18n/flat");
    assert_eq!(flat["beta:one:hello"], "Hola");
    assert_eq!(flat["alpha:one:hello"], "Bonjour");
    assert_eq!(flat["alpha:one:bye"], "Bye");
}

#[test]
#[serial]
fn flat_filters() {
    let client = client_with_sample();
    assert_eq!(
        get_json(&client, "/api/i18n/flat/beta"),
        json!({"beta:one:hello": "Hi"})
    );
    set_languages(&client, "fr/en");
    assert_eq!(
        get_json(&client, "/api/i18n/flat/alpha/two"),
        json!({"alpha:two:only_fr": "Seulement"})
    );
    assert_eq!(get_json(&client, "/api/i18n/flat/no_such_type"), json!({}));
}

#[test]
#[serial]
fn flat_and_negotiated_reject_long_filters() {
    let client = client_with_sample();
    for path in ["/api/i18n/flat/alpha/one/hello", "/api/i18n/negotiated/alpha/one/hello"] {
        let response = client.get(path).dispatch();
        assert_eq!(response.status(), Status::BadRequest, "{}", path);
        let body = json_body(response);
        assert_eq!(body["is_good"], false);
        assert_eq!(body["reason_key"], "filter_terms_count");
    }
}

#[test]
#[serial]
fn negotiated_uses_language_preferences() {
    let client = client_with_sample();
    set_languages(&client, "fr/en");
    assert_eq!(
        get_json(&client, "/api/i18n/negotiated"),
        json!({
            "alpha": {
                "one": {
                    "hello": {"language": "fr", "translation": "Bonjour"},
                    "bye": {"language": "en", "translation": "Bye"}
                },
                "two": {"only_fr": {"language": "fr", "translation": "Seulement"}}
            },
            "beta": {"one": {"hello": {"language": "en", "translation": "Hi"}}}
        })
    );
}

#[test]
#[serial]
fn negotiated_filters_and_unmatched_terms() {
    let client = client_with_sample();
    assert_eq!(
        get_json(&client, "/api/i18n/negotiated/alpha/two"),
        json!({"alpha": {"two": {"only_fr": {}}}})
    );
    assert_eq!(
        get_json(&client, "/api/i18n/negotiated/beta"),
        json!({"beta": {"one": {"hello": {"language": "en", "translation": "Hi"}}}})
    );
}

#[test]
#[serial]
fn untranslated_lists_terms_missing_a_language() {
    let client = client_with_sample();
    assert_eq!(
        sorted_strings(get_json(&client, "/api/i18n/untranslated/fr")),
        vec!["alpha:one:bye", "beta:one:hello"]
    );
    assert_eq!(
        sorted_strings(get_json(&client, "/api/i18n/untranslated/en")),
        vec!["alpha:two:only_fr"]
    );
    // Every term is untranslated into a language nobody has used
    assert_eq!(
        sorted_strings(get_json(&client, "/api/i18n/untranslated/de")).len(),
        4
    );
}

#[test]
#[serial]
fn used_languages_lists_all_languages_present() {
    let client = client_with_sample();
    assert_eq!(
        sorted_strings(get_json(&client, "/api/i18n/used-languages")),
        vec!["en", "es", "fr"]
    );
}

#[test]
#[serial]
fn endpoints_work_on_default_i18n() {
    let client = make_client();
    for path in ["flat", "negotiated", "used-languages", "untranslated/en"] {
        get_json(&client, &format!("/api/i18n/{}", path));
    }
    let used = sorted_strings(get_json(&client, "/api/i18n/used-languages"));
    assert!(used.contains(&"en".to_string()));
}
