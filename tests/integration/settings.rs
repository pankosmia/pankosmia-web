use crate::common::{json_body, make_client, read_user_settings_file, restarted_client};

use rocket::http::Status;
use rocket::local::blocking::Client;
use serde_json::{json, Value};
use serial_test::serial;

fn get_languages(client: &Client) -> Value {
    let response = client.get("/api/settings/languages").dispatch();
    assert_eq!(response.status(), Status::Ok);
    json_body(response)
}

fn post_languages(client: &Client, languages: &str) -> Status {
    client
        .post(format!("/api/settings/languages{}", languages))
        .dispatch()
        .status()
}

#[test]
#[serial]
fn get_languages_returns_an_array_with_at_least_one_language() {
    let client = make_client();
    let languages = get_languages(&client);
    assert!(!languages.as_array().expect("array").is_empty());
}

#[test]
#[serial]
fn post_keeps_order_when_english_is_present() {
    let client = make_client();
    assert_eq!(post_languages(&client, "/fr/en"), Status::Ok);
    assert_eq!(get_languages(&client), json!(["fr", "en"]));
    assert_eq!(post_languages(&client, "/en/fr"), Status::Ok);
    assert_eq!(get_languages(&client), json!(["en", "fr"]));
    assert_eq!(post_languages(&client, "/es/en/fr"), Status::Ok);
    assert_eq!(get_languages(&client), json!(["es", "en", "fr"]));
}

#[test]
#[serial]
fn post_does_not_add_english() {
    let client = make_client();
    assert_eq!(post_languages(&client, "/fr"), Status::Ok);
    assert_eq!(get_languages(&client), json!(["fr"]));
    assert_eq!(post_languages(&client, "/fr/es"), Status::Ok);
    assert_eq!(get_languages(&client), json!(["fr", "es"]));
    assert_eq!(post_languages(&client, "/en"), Status::Ok);
    assert_eq!(get_languages(&client), json!(["en"]));
}

#[test]
#[serial]
fn post_without_languages_is_rejected_and_keeps_existing() {
    let client = make_client();
    assert_eq!(post_languages(&client, "/es"), Status::Ok);
    assert_eq!(post_languages(&client, ""), Status::BadRequest);
    assert_eq!(post_languages(&client, "/"), Status::BadRequest);
    assert_eq!(get_languages(&client), json!(["es"]));
}

#[test]
#[serial]
fn post_with_bad_language_code_is_rejected() {
    let client = make_client();
    assert_eq!(post_languages(&client, "/fr"), Status::Ok);
    assert_eq!(post_languages(&client, "/fr/EN"), Status::BadRequest);
    assert_eq!(post_languages(&client, "/f"), Status::BadRequest);
    assert_eq!(get_languages(&client), json!(["fr"]));
}

#[test]
#[serial]
fn languages_are_stored_in_user_settings_and_survive_restart() {
    let client = make_client();
    assert_eq!(post_languages(&client, "/es/fr"), Status::Ok);
    assert_eq!(read_user_settings_file()["languages"], json!(["es", "fr"]));
    drop(client);
    let restarted = restarted_client();
    assert_eq!(get_languages(&restarted), json!(["es", "fr"]));
}

fn get_typography(client: &Client) -> Value {
    let response = client.get("/api/settings/typography").dispatch();
    assert_eq!(response.status(), Status::Ok);
    json_body(response)
}

fn post_typography(client: &Client, font_set: &str, size: &str, direction: &str) -> Status {
    client
        .post(format!(
            "/api/settings/typography/{}/{}/{}",
            font_set, size, direction
        ))
        .dispatch()
        .status()
}

#[test]
#[serial]
fn typography_post_then_get_round_trip() {
    let client = make_client();
    let initial = get_typography(&client);
    assert_eq!(initial["size"], "medium");
    assert_eq!(initial["direction"], "ltr");
    assert!(initial["features"].is_object());
    assert_eq!(post_typography(&client, "fonts-Pankosmia-Gentium", "x-large", "rtl"), Status::Ok);
    let updated = get_typography(&client);
    assert_eq!(updated["font_set"], "fonts-Pankosmia-Gentium");
    assert_eq!(updated["size"], "x-large");
    assert_eq!(updated["direction"], "rtl");
    assert_eq!(updated["features"], initial["features"]);
    assert_eq!(read_user_settings_file()["typography"]["size"], "x-large");
}

#[test]
#[serial]
fn typography_accepts_all_allowed_sizes_and_directions() {
    let client = make_client();
    for size in ["x-small", "small", "medium", "large", "x-large"] {
        for direction in ["ltr", "rtl"] {
            assert_eq!(post_typography(&client, "myFonts", size, direction), Status::Ok);
            let typography = get_typography(&client);
            assert_eq!(typography["size"], size);
            assert_eq!(typography["direction"], direction);
        }
    }
}

#[test]
#[serial]
fn typography_rejects_invalid_values_and_keeps_existing() {
    let client = make_client();
    assert_eq!(post_typography(&client, "goodFonts", "small", "rtl"), Status::Ok);
    let expected = get_typography(&client);
    let bad = [
        ("goodFonts", "xx-large", "ltr"),
        ("goodFonts", "xxx-large", "ltr"),
        ("goodFonts", "larger", "ltr"),
        ("goodFonts", "12px", "ltr"),
        ("goodFonts", "Large", "ltr"),
        ("goodFonts", "large", "up"),
        ("goodFonts", "large", "RTL"),
        ("1fonts", "large", "ltr"),
        ("bad--fonts", "large", "ltr"),
        ("--fonts", "large", "ltr"),
        ("bad%20fonts", "large", "ltr"),
        ("bad.fonts", "large", "ltr"),
    ];
    for (font_set, size, direction) in bad {
        assert_eq!(
            post_typography(&client, font_set, size, direction),
            Status::BadRequest,
            "{} {} {}",
            font_set,
            size,
            direction
        );
    }
    assert_eq!(get_typography(&client), expected);
}

fn get_os(client: &Client) -> Value {
    let response = client.get("/api/version").dispatch();
    assert_eq!(response.status(), Status::Ok);
    json_body(response)["os"].clone()
}

#[test]
#[serial]
fn dev_setting_force_os_set_and_clear() {
    let client = make_client();
    let real_os = get_os(&client);
    let response = client.post("/api/settings/dev-setting/force_os/android").dispatch();
    assert_eq!(response.status(), Status::Ok);
    assert_eq!(json_body(response)["is_good"], true);
    assert_eq!(get_os(&client), json!("android"));
    assert_eq!(
        client.post("/api/settings/dev-setting/force_os/windows").dispatch().status(),
        Status::Ok
    );
    assert_eq!(get_os(&client), json!("windows"));
    let response = client.post("/api/settings/dev-setting/force_os").dispatch();
    assert_eq!(response.status(), Status::Ok);
    assert_eq!(json_body(response)["is_good"], true);
    assert_eq!(get_os(&client), real_os);
}

#[test]
#[serial]
fn dev_setting_unknown_key_is_a_localised_error() {
    let client = make_client();
    for path in [
        "/api/settings/dev-setting/no_such_key/value",
        "/api/settings/dev-setting/no_such_key",
    ] {
        let response = client.post(path).dispatch();
        assert_eq!(response.status(), Status::BadRequest, "{}", path);
        let body = json_body(response);
        assert_eq!(body["is_good"], false);
        assert_eq!(body["reason"], "Dev setting 'no_such_key' not found");
    }
    assert_eq!(get_os(&client), json!(std::env::consts::OS));
}

#[test]
#[serial]
fn dev_setting_values_are_stored_as_strings() {
    let client = make_client();
    for value in ["123", "true", "null", "%7B%22a%22%3A1%7D"] {
        let path = format!("/api/settings/dev-setting/force_os/{}", value);
        assert_eq!(client.post(path).dispatch().status(), Status::Ok);
        assert!(get_os(&client).is_string(), "{}", value);
    }
    assert_eq!(get_os(&client), json!("{\"a\":1}"));
}

const GENTIUM_CSS: &str = "./test_data/working/webfonts/pankosmia-Gentium.css";

fn post_typography_feature(client: &Client, font: &str, feature: &str, value: u8) -> Status {
    client
        .post(format!(
            "/api/settings/typography-feature/{}/{}/{}",
            font, feature, value
        ))
        .dispatch()
        .status()
}

fn gentium_css() -> String {
    std::fs::read_to_string(GENTIUM_CSS).expect("read working Gentium css")
}

fn stored_feature_value(font: &str, feature: &str) -> Value {
    read_user_settings_file()["typography"]["features"][font]
        .as_array()
        .expect("font features as array")
        .iter()
        .find(|f| f["key"] == feature)
        .unwrap_or_else(|| panic!("feature {} not found", feature))["value"]
        .clone()
}

#[test]
#[serial]
fn typography_feature_updates_working_css_and_settings() {
    let client = make_client();
    assert_eq!(post_typography_feature(&client, "Gentium", "smcp", 0), Status::Ok);
    assert!(gentium_css().contains("\"smcp\" 0"));

    assert_eq!(post_typography_feature(&client, "Gentium", "smcp", 1), Status::Ok);
    let css = gentium_css();
    assert!(css.contains("\"smcp\" 1"), "{}", css);
    assert!(css.contains("\"c2sc\" 0"), "other features unchanged: {}", css);
    assert_eq!(stored_feature_value("Gentium", "smcp"), json!(1));

    assert_eq!(post_typography_feature(&client, "Gentium", "smcp", 0), Status::Ok);
    assert!(gentium_css().contains("\"smcp\" 0"));
    assert_eq!(stored_feature_value("Gentium", "smcp"), json!(0));
}

#[test]
#[serial]
fn typography_feature_change_persists_across_restart() {
    let client = make_client();
    assert_eq!(post_typography_feature(&client, "Gentium", "c2sc", 1), Status::Ok);
    drop(client);
    let _restarted = restarted_client();
    assert_eq!(stored_feature_value("Gentium", "c2sc"), json!(1));
    assert!(gentium_css().contains("\"c2sc\" 1"));
}

#[test]
#[serial]
fn typography_feature_rejects_unknown_feature_and_font() {
    let client = make_client();
    assert_eq!(post_typography_feature(&client, "Gentium", "smcp", 1), Status::Ok);
    let before = gentium_css();
    let settings_before = read_user_settings_file();
    for (font, feature, reason) in [
        ("Gentium", "nope", "Unknown typography feature 'nope' for font 'Gentium'"),
        ("NoSuchFont", "smcp", "Unknown typography font: NoSuchFont"),
    ] {
        let response = client
            .post(format!("/api/settings/typography-feature/{}/{}/1", font, feature))
            .dispatch();
        assert_eq!(response.status(), Status::NotFound, "{} {}", font, feature);
        let body = json_body(response);
        assert_eq!(body["is_good"], false);
        assert_eq!(body["reason"], reason);
    }
    assert_eq!(gentium_css(), before);
    assert_eq!(read_user_settings_file(), settings_before);
}

#[test]
#[serial]
fn typography_feature_rejects_bad_value() {
    let client = make_client();
    assert_eq!(post_typography_feature(&client, "Gentium", "smcp", 1), Status::Ok);
    let before = gentium_css();
    let path = "/api/settings/typography-feature/Gentium/smcp/notanumber";
    assert_ne!(client.post(path).dispatch().status(), Status::Ok);
    assert_eq!(gentium_css(), before);
}

#[test]
#[serial]
fn typography_feature_css_is_rewritten_in_valid_format_at_startup() {
    let client = make_client();
    let css = gentium_css();
    assert!(css.contains("\"smcp\" 0"), "{}", css);
    assert!(!css.contains("\"smcp\": 0"), "{}", css);
    drop(client);
}
