use crate::common::{json_body, make_client};

use rocket::http::{ContentType, Status};
use rocket::local::blocking::Client;
use serde_json::{json, Value};
use serial_test::serial;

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
    let response = client
        .post("/api/i18n")
        .header(ContentType::JSON)
        .body(i18n.to_string())
        .dispatch();
    assert_eq!(response.status(), Status::Ok);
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
