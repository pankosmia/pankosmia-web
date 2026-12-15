use crate::common::{copy_repo, json_body, make_client, working_repo_path};
use rocket::http::{ContentType, Status};
use rocket::local::blocking::Client;
use serde_json::{json, Value};
use serial_test::serial;
use std::path::Path;

const SRC: &str = "_local_/_local_/fr_psle";

fn repo_exists(repo_path: &str) -> bool {
    Path::new(&working_repo_path(repo_path)).join("metadata.json").is_file()
}

fn summary(client: &Client, repo_path: &str) -> Value {
    let response = client
        .get(format!("/api/burrito/metadata/summary/{}", repo_path))
        .dispatch();
    assert_eq!(response.status(), Status::Ok);
    json_body(response)
}

#[test]
#[serial]
fn copy_repo_endpoint() {
    let client = make_client();
    copy_repo("fr_psle", "_local_/_local_");

    // Plain copy keeps the source and the metadata
    let response = client
        .post(format!("/api/git/copy/{}?target_path=_local_/_local_/copy1", SRC))
        .dispatch();
    assert_eq!(response.status(), Status::Ok);
    assert!(repo_exists(SRC));
    assert!(repo_exists("_local_/_local_/copy1"));
    assert_eq!(summary(&client, "_local_/_local_/copy1"), summary(&client, SRC));

    // Target must not already exist
    let response = client
        .post(format!("/api/git/copy/{}?target_path=_local_/_local_/copy1", SRC))
        .dispatch();
    assert_eq!(response.status(), Status::BadRequest);

    // Source must exist
    let response = client
        .post("/api/git/copy/_local_/_local_/missing?target_path=_local_/_local_/copy2")
        .dispatch();
    assert_eq!(response.status(), Status::BadRequest);
    assert!(!repo_exists("_local_/_local_/copy2"));

    // delete_src and add_ignore: the source is moved, and a .gitignore is added
    let response = client
        .post(format!(
            "/api/git/copy/{}?target_path=_local_/_local_/copy3&delete_src=true&add_ignore=true",
            SRC
        ))
        .dispatch();
    assert_eq!(response.status(), Status::Ok);
    assert!(!repo_exists(SRC));
    assert!(repo_exists("_local_/_local_/copy3"));
    assert!(Path::new(&working_repo_path("_local_/_local_/copy3")).join(".gitignore").is_file());
}

#[test]
#[serial]
fn fork_repo_endpoint() {
    let client = make_client();
    copy_repo("fr_psle", "_local_/_local_");
    let before = summary(&client, SRC);
    assert_eq!(before["name"], "Pain Sur Les Eaux");
    assert_eq!(before["language_code"], "fr");

    let payload = json!({
        "name": "Brot Auf Dem Wasser",
        "description": "Eine neue Beschreibung",
        "abbreviation": "BADW",
        "language_code": "de",
        "language_name": "Ignored for non-custom codes",
        "script_direction": "rtl",
        "copyright": "© Me2"
    });
    let response = client
        .post(format!("/api/git/fork/{}?target_path=_local_/_local_/forked", SRC))
        .header(ContentType::JSON)
        .body(payload.to_string())
        .dispatch();
    assert_eq!(response.status(), Status::Ok);

    let forked = summary(&client, "_local_/_local_/forked");
    assert_eq!(forked["name"], "Brot Auf Dem Wasser");
    assert_eq!(forked["description"], "Eine neue Beschreibung");
    assert_eq!(forked["abbreviation"], "BADW");
    assert_eq!(forked["language_code"], "de");
    // Non-custom language names come from the lookup
    assert_eq!(forked["language_name"], "German, Standard");
    assert_eq!(forked["script_direction"], "rtl");
    assert_eq!(forked["copyright"], "© Me2");
    // Unedited content is carried over
    assert_eq!(forked["book_codes"], before["book_codes"]);

    // The source is untouched
    assert_eq!(summary(&client, SRC)["name"], "Pain Sur Les Eaux");
    assert_eq!(summary(&client, SRC)["copyright"], before["copyright"]);

    // Target must not already exist
    let response = client
        .post(format!("/api/git/fork/{}?target_path=_local_/_local_/forked", SRC))
        .header(ContentType::JSON)
        .body(payload.to_string())
        .dispatch();
    assert_eq!(response.status(), Status::BadRequest);
}

#[test]
#[serial]
fn delete_repo_endpoint() {
    let client = make_client();
    copy_repo("fr_psle", "_local_/_local_");
    assert!(repo_exists(SRC));

    let response = client.post(format!("/api/git/delete/{}", SRC)).dispatch();
    assert_eq!(response.status(), Status::Ok);
    assert!(!repo_exists(SRC));

    // Deleting a missing repo fails
    let response = client.post(format!("/api/git/delete/{}", SRC)).dispatch();
    assert_eq!(response.status(), Status::BadRequest);
}
