use crate::common::{copy_repo, make_client, repo_status};
use rocket::http::{ContentType, Status};
use serde_json::{Value, json};
use serial_test::serial;

#[test]
#[serial]
fn status() {
    let client = make_client();
    copy_repo("fr_psle", "_local_/_local_");

    // No changes
    let status = repo_status(&client, "_local_/_local_/fr_psle");
    assert_eq!(status.as_array().expect("status as array").len(), 0);

    // Make some changes
    // - Add 2JN
    let mut payload = json!({"payload": "\\id 2JN\n"}).to_string();
    let mut response = client
        .post("/api/burrito/ingredient/raw/_local_/_local_/fr_psle?ipath=2JN.usfm")
        .header(ContentType::JSON)
        .body(payload)
        .dispatch();
    assert_eq!(response.status(), Status::Ok);
    // - Modify 3JN, no_bak
    payload = json!({"payload": "\\id 3JN\n"}).to_string();
    response = client
        .post("/api/burrito/ingredient/raw/_local_/_local_/fr_psle?ipath=3JN.usfm&no_bak")
        .header(ContentType::JSON)
        .body(payload)
        .dispatch();
    assert_eq!(response.status(), Status::Ok);
    // - delete vrs.json
    response = client
        .post("/api/burrito/ingredient/delete/_local_/_local_/fr_psle?ipath=vrs.json&no_bak")
        .dispatch();
    assert_eq!(response.status(), Status::Ok);

    // Status changes
    let status = repo_status(&client, "_local_/_local_/fr_psle");
    let status_array = status.as_array().expect("status as array");
    assert_eq!(status_array.len(), 3);
    assert_eq!(
        status_array
            .iter()
            .filter(|e| -> bool { e["change_type"].as_str().expect("element as str") == "deleted" })
            .collect::<Vec<&Value>>()
            .len(),
        1
    );
    assert_eq!(
        status_array
            .iter()
            .filter(|e| -> bool { e["change_type"].as_str().expect("element as str") == "new" })
            .collect::<Vec<&Value>>()
            .len(),
        1
    );
    assert_eq!(
        status_array
            .iter()
            .filter(|e| -> bool { e["change_type"].as_str().expect("element as str") == "modified" })
            .collect::<Vec<&Value>>()
            .len(),
        1
    );
}
