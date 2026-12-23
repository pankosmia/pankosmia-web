use crate::common::{copy_bad_burrito, copy_repo, json_body, make_client, FR_PSLE};

use rocket::http::{ContentType, Status};
use rocket::local::blocking::Client;
use serde_json::Value;
use serial_test::serial;

fn audit(client: &Client, repo_path: &str) -> Vec<Value> {
    let response = client
        .get(format!("/api/burrito/audit/{}", repo_path))
        .dispatch();
    assert_eq!(response.status(), Status::Ok);
    assert_eq!(response.content_type(), Some(ContentType::JSON));
    json_body(response).as_array().expect("report as array").clone()
}

fn failed_names(report: &[Value]) -> Vec<String> {
    report
        .iter()
        .filter(|check| check["success"] == false)
        .map(|check| check["name"].as_str().expect("name as string").to_string())
        .collect()
}

fn audit_bad_burrito(name: &str) -> Vec<Value> {
    let client = make_client();
    copy_bad_burrito(name);
    audit(&client, &format!("_local_/_local_/{}", name))
}

#[test]
#[serial]
fn well_formed_burrito_has_no_shape_failures() {
    let client = make_client();
    copy_repo("fr_psle", "_local_/_local_");
    let report = audit(&client, FR_PSLE);
    assert!(!report.is_empty());
    let failed: Vec<String> = failed_names(&report)
        .into_iter()
        .filter(|name| name.starts_with("BurritoShape"))
        .collect();
    assert_eq!(failed, Vec::<String>::new());
}

#[test]
#[serial]
fn missing_burrito_fails_container_check() {
    let client = make_client();
    let report = audit(&client, "_local_/_local_/no_such_burrito");
    assert!(failed_names(&report).contains(&"BurritoShape:Container:Exists".to_string()));
}

#[test]
#[serial]
fn no_metadata() {
    let report = audit_bad_burrito("no_metadata");
    assert!(failed_names(&report).contains(&"BurritoShape:Metadata:Exists".to_string()));
}

#[test]
#[serial]
fn metadata_not_json() {
    let report = audit_bad_burrito("metadata_not_json");
    assert!(failed_names(&report).contains(&"BurritoShape:Metadata:IsJson".to_string()));
}

#[test]
#[serial]
fn no_ingredients() {
    let report = audit_bad_burrito("no_ingredients");
    assert!(failed_names(&report).contains(&"BurritoShape:Ingredients:Exists".to_string()));
}

#[test]
#[serial]
fn ingredients_is_file() {
    let report = audit_bad_burrito("ingredients_is_file");
    assert!(failed_names(&report).contains(&"BurritoShape:Ingredients:IsDir".to_string()));
}

#[test]
#[serial]
fn unexpected_content() {
    let report = audit_bad_burrito("unexpected_content");
    let unexpected = report
        .iter()
        .find(|check| check["name"] == "BurritoShape:Content:Unexpected")
        .expect("unexpected content check");
    assert_eq!(unexpected["success"], false);
    assert_eq!(unexpected["data"], serde_json::json!(["stray.txt"]));
}

#[test]
#[serial]
fn metadata_missing_format_fails_validation() {
    let report = audit_bad_burrito("metadata_missing_format");
    assert!(failed_names(&report).contains(&"Metadata:Validation:Validates".to_string()));
}

#[test]
#[serial]
fn well_formed_burrito_passes_validation() {
    let client = make_client();
    copy_repo("fr_psle", "_local_/_local_");
    let report = audit(&client, FR_PSLE);
    assert_eq!(failed_names(&report), Vec::<String>::new());
}
