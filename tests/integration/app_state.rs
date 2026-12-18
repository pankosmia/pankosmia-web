use crate::common::{json_body, make_client, read_app_state_file, restarted_client};

use rocket::http::{ContentType, Status};
use rocket::local::blocking::Client;
use serde_json::{json, Value};
use serial_test::serial;

fn get_json(client: &Client, path: &str) -> Value {
    let response = client.get(path).dispatch();
    assert_eq!(response.status(), Status::Ok, "GET {}", path);
    assert_eq!(response.content_type(), Some(ContentType::JSON));
    json_body(response)
}

fn post_ok(client: &Client, path: &str) {
    let response = client.post(path.to_string()).dispatch();
    assert_eq!(response.status(), Status::Ok, "POST {}", path);
    assert_eq!(json_body(response)["is_good"], true);
}

fn post_word(client: &Client, word: Value) -> Status {
    client
        .post("/api/app-state/word")
        .header(ContentType::JSON)
        .body(word.to_string())
        .dispatch()
        .status()
}

fn alignment(client: &Client) -> Value {
    get_json(client, "/api/app-state/alignment")
}

fn project(client: &Client) -> Value {
    get_json(client, "/api/app-state/current-project")
}

const PROJECT: &str = "_local_/_local_/fr_psle";

fn word() -> Value {
    json!({"target": "amour", "source": "agape", "lemma": "agapao"})
}

#[test]
#[serial]
fn initially_no_project_and_no_alignment() {
    let client = make_client();
    assert_eq!(project(&client), Value::Null);
    assert_eq!(alignment(&client), json!({"snippet": null, "word": null}));
}

#[test]
#[serial]
fn set_and_unset_current_project() {
    let client = make_client();
    post_ok(&client, &format!("/api/app-state/current-project/{}", PROJECT));
    let expected = json!({"source": "_local_", "organization": "_local_", "project": "fr_psle"});
    assert_eq!(project(&client), expected);
    assert_eq!(read_app_state_file()["current_project"], expected);
    post_ok(&client, "/api/app-state/current-project");
    assert_eq!(project(&client), Value::Null);
    assert_eq!(read_app_state_file()["current_project"], Value::Null);
}

#[test]
#[serial]
fn snippet_replaces_word() {
    let client = make_client();
    assert_eq!(post_word(&client, word()), Status::Ok);
    post_ok(&client, "/api/app-state/snippet/in_the_beginning");
    assert_eq!(
        alignment(&client),
        json!({"snippet": "in_the_beginning", "word": null})
    );
    let on_disk = read_app_state_file();
    assert_eq!(on_disk["snippet"], "in_the_beginning");
    assert_eq!(on_disk["word"], Value::Null);
}

#[test]
#[serial]
fn word_replaces_snippet() {
    let client = make_client();
    post_ok(&client, "/api/app-state/snippet/in_the_beginning");
    assert_eq!(post_word(&client, word()), Status::Ok);
    assert_eq!(alignment(&client), json!({"snippet": null, "word": word()}));
    let on_disk = read_app_state_file();
    assert_eq!(on_disk["snippet"], Value::Null);
    assert_eq!(on_disk["word"], word());
}

#[test]
#[serial]
fn word_may_have_only_some_fields() {
    let client = make_client();
    assert_eq!(post_word(&client, json!({"lemma": "agapao"})), Status::Ok);
    assert_eq!(
        alignment(&client)["word"],
        json!({"target": null, "source": null, "lemma": "agapao"})
    );
}

#[test]
#[serial]
fn word_needs_at_least_one_field() {
    let client = make_client();
    post_ok(&client, "/api/app-state/snippet/keep_me");
    for body in [json!({}), json!({"target": null, "source": null, "lemma": null})] {
        let response = client
            .post("/api/app-state/word")
            .header(ContentType::JSON)
            .body(body.to_string())
            .dispatch();
        assert_eq!(response.status(), Status::BadRequest);
        let reply = json_body(response);
        assert_eq!(reply["is_good"], false);
        assert_eq!(reply["reason_key"], "lemma_params_missing");
    }
    assert_eq!(alignment(&client), json!({"snippet": "keep_me", "word": null}));
}

#[test]
#[serial]
fn word_rejects_bad_payloads() {
    let client = make_client();
    let not_json = client
        .post("/api/app-state/word")
        .header(ContentType::JSON)
        .body("{not json")
        .dispatch();
    assert_ne!(not_json.status(), Status::Ok);
    let wrong_type = client
        .post("/api/app-state/word")
        .header(ContentType::Plain)
        .body(word().to_string())
        .dispatch();
    assert_ne!(wrong_type.status(), Status::Ok);
    assert_ne!(post_word(&client, json!({"target": 5})), Status::Ok);
    assert_eq!(alignment(&client), json!({"snippet": null, "word": null}));
}

#[test]
#[serial]
fn empty_alignment_clears_snippet_and_word() {
    let client = make_client();
    post_ok(&client, "/api/app-state/snippet/in_the_beginning");
    post_ok(&client, "/api/app-state/empty-alignment");
    assert_eq!(alignment(&client), json!({"snippet": null, "word": null}));
    assert_eq!(post_word(&client, word()), Status::Ok);
    post_ok(&client, "/api/app-state/empty-alignment");
    assert_eq!(alignment(&client), json!({"snippet": null, "word": null}));
    let on_disk = read_app_state_file();
    assert_eq!(on_disk["snippet"], Value::Null);
    assert_eq!(on_disk["word"], Value::Null);
}

#[test]
#[serial]
fn setting_project_keeps_alignment_and_bcv() {
    let client = make_client();
    post_ok(&client, "/api/navigation/bcv/JHN/3/16");
    post_ok(&client, "/api/app-state/snippet/some_snippet");
    post_ok(&client, &format!("/api/app-state/current-project/{}", PROJECT));
    assert_eq!(alignment(&client), json!({"snippet": "some_snippet", "word": null}));
    let on_disk = read_app_state_file();
    assert_eq!(on_disk["snippet"], "some_snippet");
    assert_eq!(on_disk["bcv"]["book_code"], "JHN");
    post_ok(&client, "/api/app-state/empty-alignment");
    post_ok(&client, "/api/app-state/current-project");
    assert_eq!(read_app_state_file()["bcv"]["book_code"], "JHN");
}

#[test]
#[serial]
fn alignment_changes_keep_project_and_bcv() {
    let client = make_client();
    post_ok(&client, "/api/navigation/bcv/JHN/3/16");
    post_ok(&client, &format!("/api/app-state/current-project/{}", PROJECT));
    post_ok(&client, "/api/app-state/snippet/some_snippet");
    assert_eq!(post_word(&client, word()), Status::Ok);
    post_ok(&client, "/api/app-state/empty-alignment");
    let on_disk = read_app_state_file();
    assert_eq!(on_disk["current_project"]["project"], "fr_psle");
    assert_eq!(on_disk["bcv"]["book_code"], "JHN");
    assert_eq!(project(&client)["project"], "fr_psle");
}

#[test]
#[serial]
fn bcv_change_clears_alignment_but_keeps_project() {
    let client = make_client();
    post_ok(&client, &format!("/api/app-state/current-project/{}", PROJECT));
    assert_eq!(post_word(&client, word()), Status::Ok);
    post_ok(&client, "/api/navigation/bcv/JHN/3/16");
    assert_eq!(alignment(&client), json!({"snippet": null, "word": null}));
    assert_eq!(project(&client)["project"], "fr_psle");
    assert_eq!(read_app_state_file()["current_project"]["project"], "fr_psle");
}

#[test]
#[serial]
fn state_persists_across_restart() {
    let client = make_client();
    post_ok(&client, &format!("/api/app-state/current-project/{}", PROJECT));
    assert_eq!(post_word(&client, word()), Status::Ok);
    drop(client);
    let restarted = restarted_client();
    assert_eq!(project(&restarted)["project"], "fr_psle");
    assert_eq!(alignment(&restarted), json!({"snippet": null, "word": word()}));
    post_ok(&restarted, "/api/app-state/snippet/after_restart");
    drop(restarted);
    let restarted_again = restarted_client();
    assert_eq!(
        alignment(&restarted_again),
        json!({"snippet": "after_restart", "word": null})
    );
}
