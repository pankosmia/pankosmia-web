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
