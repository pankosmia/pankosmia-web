use crate::common::{json_body, make_client};

use rocket::http::ContentType;
use rocket::http::Status;
use rocket::local::blocking::Client;
use serial_test::serial;

#[test]
#[serial]
fn clients() {
    let client = make_client();
    let response = client.get("/api/list-clients").dispatch();
    assert_eq!(response.status(), Status::Ok);
    assert_eq!(response.content_type(), Some(ContentType::JSON));
    let response_json = json_body(response);
    assert!(
        response_json
            .as_array()
            .expect("response as array")
            .len()
            == 1
    );
}

/// GET a path without following redirects, asserting a 303, and return the Location header
fn redirect_location(client: &Client, path: &str) -> String {
    let response = client.get(path).dispatch();
    assert_eq!(response.status(), Status::SeeOther, "GET {}", path);
    response
        .headers()
        .get_one("Location")
        .expect("Location header")
        .to_string()
}

/// Follow 303 redirects from path until a non-redirect response, returning the final status
fn follow_redirects(client: &Client, path: &str) -> Status {
    let mut current = path.to_string();
    for _ in 0..5 {
        let response = client.get(current.clone()).dispatch();
        if response.status() != Status::SeeOther {
            return response.status();
        }
        current = response
            .headers()
            .get_one("Location")
            .expect("Location header")
            .to_string();
    }
    panic!("too many redirects for {}", path);
}

#[test]
#[serial]
fn redirect_to_homepage() {
    let client = make_client();
    for path in ["/", "/clients/main"] {
        assert_eq!(redirect_location(&client, path), "/clients/foo");
        assert_eq!(follow_redirects(&client, path), Status::Ok);
    }
}

#[test]
#[serial]
fn redirect_favicons() {
    let client = make_client();
    for path in [
        "/favicon.ico",
        "/clients/main/favicon.ico",
        "/api/favicon.ico",
        "/api/clients/main/favicon.ico",
    ] {
        assert_eq!(
            redirect_location(&client, path),
            "/clients/foo/favicon.ico",
            "{}",
            path
        );
        assert_eq!(follow_redirects(&client, path), Status::Ok, "{}", path);
    }
}

fn read_json_file(path: &str) -> serde_json::Value {
    let text = std::fs::read_to_string(path).unwrap_or_else(|e| panic!("read '{}': {}", path, e));
    serde_json::from_str(&text).unwrap_or_else(|e| panic!("parse '{}': {}", path, e))
}

#[test]
#[serial]
fn client_interfaces() {
    let client = make_client();
    let response = client.get("/api/client-interfaces").dispatch();
    assert_eq!(response.status(), Status::Ok);
    assert_eq!(response.content_type(), Some(ContentType::JSON));
    let metadata = read_json_file("./test_data/resources/lib/clients/foo/pankosmia_metadata.json");
    let expected = serde_json::json!({ "foo": { "endpoints": metadata["endpoints"] } });
    assert_eq!(json_body(response), expected);
}

#[test]
#[serial]
fn client_config() {
    let client = make_client();
    let response = client.get("/api/client-config").dispatch();
    assert_eq!(response.status(), Status::Ok);
    assert_eq!(response.content_type(), Some(ContentType::JSON));
    let expected =
        read_json_file("./test_data/resources/lib/app_resources/product/client_config.json");
    assert_eq!(json_body(response), expected);
}

/// The storage id the foo client ships in its storage_id.json (as the React client would read it)
fn foo_storage_id() -> String {
    read_json_file("./test_data/resources/lib/clients/foo/storage_id.json")["id"]
        .as_str()
        .expect("storage id as str")
        .to_string()
}

#[test]
#[serial]
fn client_settings_get_bad_storage_id() {
    let client = make_client();
    let response = client.get("/api/client-settings/not-a-storage-id").dispatch();
    assert_eq!(response.status(), Status::BadRequest);
}

#[test]
#[serial]
fn client_settings_post_bad_storage_id() {
    let client = make_client();
    let response = client
        .post("/api/client-settings/not-a-storage-id")
        .header(ContentType::JSON)
        .body(r#"{"settings": {"a": 1}}"#)
        .dispatch();
    assert_eq!(response.status(), Status::BadRequest);
}

#[test]
#[serial]
fn client_settings_post_non_object() {
    let client = make_client();
    let url = format!("/api/client-settings/{}", foo_storage_id());
    for body in [r#"{"settings": [1, 2]}"#, r#"[1, 2]"#] {
        let response = client
            .post(url.clone())
            .header(ContentType::JSON)
            .body(body)
            .dispatch();
        assert_eq!(response.status(), Status::BadRequest, "{}", body);
    }
    // Nothing was stored
    let response = client.get(url).dispatch();
    assert_eq!(json_body(response), serde_json::json!({}));
}

#[test]
#[serial]
fn client_settings_round_trip() {
    let client = make_client();
    let url = format!("/api/client-settings/{}", foo_storage_id());

    let response = client.get(url.clone()).dispatch();
    assert_eq!(response.status(), Status::Ok);
    assert_eq!(json_body(response), serde_json::json!({}));

    let settings = serde_json::json!({"colour": "blue", "nested": {"sizes": [1, 2, 3]}});
    let response = client
        .post(url.clone())
        .header(ContentType::JSON)
        .body(serde_json::json!({ "settings": settings }).to_string())
        .dispatch();
    assert_eq!(response.status(), Status::Ok);

    let response = client.get(url).dispatch();
    assert_eq!(response.status(), Status::Ok);
    assert_eq!(json_body(response), settings);
}
