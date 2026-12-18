use crate::common::{json_body, make_client, post_multipart_file};

use rocket::http::{ContentType, Status};
use serial_test::serial;

const PAYLOAD: &[u8] = b"<html><body><p>Temporary \xF0\x9F\x8C\x8D data</p></body></html>";

fn post_temp(client: &rocket::local::blocking::Client, bytes: &[u8]) -> String {
    let response = post_multipart_file(client, "/api/temp/bytes".to_string(), bytes);
    assert_eq!(response.status(), Status::Ok);
    assert_eq!(response.content_type(), Some(ContentType::JSON));
    json_body(response)["uuid"]
        .as_str()
        .expect("uuid as str")
        .to_string()
}

#[test]
#[serial]
fn write_then_read_bytes() {
    let client = make_client();
    let temp_id = post_temp(&client, PAYLOAD);
    let response = client.get(format!("/api/temp/bytes/{}", temp_id)).dispatch();
    assert_eq!(response.status(), Status::Ok);
    assert_eq!(
        response.content_type(),
        Some(ContentType::new("application", "octet-stream"))
    );
    assert_eq!(response.into_bytes().expect("body"), PAYLOAD);
}

#[test]
#[serial]
fn write_then_read_html() {
    let client = make_client();
    let temp_id = post_temp(&client, PAYLOAD);
    let response = client.get(format!("/api/temp/html/{}", temp_id)).dispatch();
    assert_eq!(response.status(), Status::Ok);
    assert_eq!(response.content_type(), Some(ContentType::HTML));
    assert_eq!(response.into_bytes().expect("body"), PAYLOAD);
}

#[test]
#[serial]
fn write_generates_distinct_ids() {
    let client = make_client();
    let first = post_temp(&client, b"one");
    let second = post_temp(&client, b"two");
    assert_ne!(first, second);
    let response = client.get(format!("/api/temp/bytes/{}", first)).dispatch();
    assert_eq!(response.into_bytes().expect("body"), b"one");
}

#[test]
#[serial]
fn read_unknown_id() {
    let client = make_client();
    for kind in ["bytes", "html"] {
        let response = client
            .get(format!("/api/temp/{}/no_such_temp_id", kind))
            .dispatch();
        assert_eq!(response.status(), Status::BadRequest, "{}", kind);
        assert_eq!(response.content_type(), Some(ContentType::JSON), "{}", kind);
        assert_eq!(json_body(response)["is_good"], false, "{}", kind);
    }
}

#[test]
#[serial]
fn write_requires_multipart() {
    let client = make_client();
    let response = client
        .post("/api/temp/bytes")
        .header(ContentType::Binary)
        .body(PAYLOAD)
        .dispatch();
    assert_ne!(response.status(), Status::Ok);
}
