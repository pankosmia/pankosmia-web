use super::json_body;
use rocket::http::Status;
use rocket::local::blocking::Client;
use serde_json::Value;

/// GET raw metadata for repo_path, eg "_local_/_local_/fr_psle"
pub(crate) fn get_raw_metadata(client: &Client, repo_path: &str) -> Value {
    let response = client
        .get(format!("/api/burrito/metadata/raw/{}", repo_path))
        .dispatch();
    assert_eq!(response.status(), Status::Ok);
    json_body(response)
}

/// GET metadata summary for repo_path, eg "_local_/_local_/fr_psle"
pub(crate) fn get_metadata_summary(client: &Client, repo_path: &str) -> Value {
    let response = client
        .get(format!("/api/burrito/metadata/summary/{}", repo_path))
        .dispatch();
    assert_eq!(response.status(), Status::Ok);
    json_body(response)
}
