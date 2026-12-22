use crate::common::{json_body, make_client, restarted_client, read_user_settings_file};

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
fn post_appends_english_when_missing() {
    let client = make_client();
    assert_eq!(post_languages(&client, "/fr"), Status::Ok);
    assert_eq!(get_languages(&client), json!(["fr", "en"]));
    assert_eq!(post_languages(&client, "/fr/es"), Status::Ok);
    assert_eq!(get_languages(&client), json!(["fr", "es", "en"]));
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
    assert_eq!(get_languages(&client), json!(["es", "en"]));
}

#[test]
#[serial]
fn post_with_bad_language_code_is_rejected() {
    let client = make_client();
    assert_eq!(post_languages(&client, "/fr"), Status::Ok);
    assert_eq!(post_languages(&client, "/fr/EN"), Status::BadRequest);
    assert_eq!(post_languages(&client, "/f"), Status::BadRequest);
    assert_eq!(get_languages(&client), json!(["fr", "en"]));
}

#[test]
#[serial]
fn languages_are_stored_in_user_settings_and_survive_restart() {
    let client = make_client();
    assert_eq!(post_languages(&client, "/es/fr"), Status::Ok);
    assert_eq!(read_user_settings_file()["languages"], json!(["es", "fr", "en"]));
    drop(client);
    let restarted = restarted_client();
    assert_eq!(get_languages(&restarted), json!(["es", "fr", "en"]));
}
