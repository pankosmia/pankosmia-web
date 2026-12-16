use crate::common::{copy_repo, json_body, make_client};

use rocket::http::{ContentType, Status};
use rocket::local::blocking::{Client, LocalResponse};
use serde_json::Value;
use serial_test::serial;
use std::fs::remove_dir_all;
use std::io::{Cursor, Write};
use zip::write::SimpleFileOptions;
use zip::ZipWriter;

const ORIGINAL: &str = "_local_/_local_/fr_psle";
const IMPORTED: &str = "_local_/_sideloaded_/fr_psle";

fn raw_metadata(client: &Client, repo_path: &str) -> Value {
    let response = client
        .get(format!("/api/burrito/metadata/raw/{}", repo_path))
        .dispatch();
    assert_eq!(response.status(), Status::Ok);
    json_body(response)
}

fn post_zip_response<'c>(client: &'c Client, repo_path: &str, zip: &[u8]) -> LocalResponse<'c> {
    let boundary = "zippedrepotestboundary";
    let mut body = format!(
        "--{}\r\nContent-Disposition: form-data; name=\"file\"; filename=\"repo.zip\"\r\nContent-Type: application/zip\r\n\r\n",
        boundary
    )
    .into_bytes();
    body.extend_from_slice(zip);
    body.extend_from_slice(format!("\r\n--{}--\r\n", boundary).as_bytes());
    client
        .post(format!("/api/burrito/zipped/{}", repo_path))
        .header(
            ContentType::new("multipart", "form-data").with_params(("boundary", boundary)),
        )
        .body(body)
        .dispatch()
}

fn post_zip(client: &Client, repo_path: &str, zip: &[u8]) -> Status {
    post_zip_response(client, repo_path, zip).status()
}

fn imported_reason_key(client: &Client, zip: &[u8]) -> String {
    let response = post_zip_response(client, IMPORTED, zip);
    assert_eq!(response.status(), Status::BadRequest);
    json_body(response)["reason_key"].as_str().unwrap().to_string()
}

fn zip_without_metadata() -> Vec<u8> {
    let mut writer = ZipWriter::new(Cursor::new(Vec::new()));
    writer
        .start_file("readme.txt", SimpleFileOptions::default())
        .unwrap();
    writer.write_all(b"hello").unwrap();
    writer.finish().unwrap().into_inner()
}

#[test]
#[serial]
fn zipped_repo_round_trip() {
    let client = make_client();
    copy_repo("fr_psle", "_local_/_local_");
    let original_metadata = raw_metadata(&client, ORIGINAL);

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
        imported_reason_key(&client, &zip_without_metadata()),
        "zip_not_burrito"
    );

    // Delete the repo and import the zip as a sideloaded repo
    remove_dir_all(crate::common::working_repo_path(ORIGINAL)).unwrap();
    assert_eq!(post_zip(&client, IMPORTED, &zip), Status::Ok);
    assert_eq!(raw_metadata(&client, IMPORTED), original_metadata);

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
