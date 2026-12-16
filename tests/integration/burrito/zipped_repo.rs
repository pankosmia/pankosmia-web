use crate::common::{copy_repo, get_raw_metadata, json_body, make_client, make_zip, post_multipart_file};

use rocket::http::{ContentType, Status};
use rocket::local::blocking::Client;
use serial_test::serial;
use std::fs::remove_dir_all;

const ORIGINAL: &str = "_local_/_local_/fr_psle";
const IMPORTED: &str = "_local_/_sideloaded_/fr_psle";

fn post_zip(client: &Client, repo_path: &str, zip: &[u8]) -> Status {
    post_multipart_file(client, format!("/api/burrito/zipped/{}", repo_path), zip).status()
}

fn imported_reason_key(client: &Client, zip: &[u8]) -> String {
    let response = post_multipart_file(client, format!("/api/burrito/zipped/{}", IMPORTED), zip);
    assert_eq!(response.status(), Status::BadRequest);
    json_body(response)["reason_key"].as_str().unwrap().to_string()
}

#[test]
#[serial]
fn zipped_repo_round_trip() {
    let client = make_client();
    copy_repo("fr_psle", "_local_/_local_");
    let original_metadata = get_raw_metadata(&client, ORIGINAL);

    // Zip the repo
    let response = client
        .get(format!("/api/burrito/zipped/{}", ORIGINAL))
        .dispatch();
    assert_eq!(response.status(), Status::Ok);
    assert_eq!(response.content_type(), Some(ContentType::ZIP));
    let zip = response.into_bytes().expect("zip bytes");
    assert!(!zip.is_empty());

    // Only _local_/_sideloaded_ is accepted
    assert_eq!(post_zip(&client, ORIGINAL, &zip), Status::BadRequest);
    assert_eq!(
        post_zip(&client, "_local_/_local_/fr_psle2", &zip),
        Status::BadRequest
    );

    // Not a burrito
    assert_eq!(imported_reason_key(&client, b"not a zip"), "zip_read_error");
    assert_eq!(
        imported_reason_key(&client, &make_zip(&[("readme.txt", b"hello")])),
        "zip_not_burrito"
    );

    // Delete the repo and import the zip as a sideloaded repo
    remove_dir_all(crate::common::working_repo_path(ORIGINAL)).unwrap();
    assert_eq!(post_zip(&client, IMPORTED, &zip), Status::Ok);
    assert_eq!(get_raw_metadata(&client, IMPORTED), original_metadata);

    // Cannot overwrite an existing repo
    assert_eq!(post_zip(&client, IMPORTED, &zip), Status::BadRequest);
}

#[test]
#[serial]
fn get_zipped_repo_missing() {
    let client = make_client();
    let response = client
        .get(format!("/api/burrito/zipped/{}", ORIGINAL))
        .dispatch();
    assert_eq!(response.status(), Status::BadRequest);
}
