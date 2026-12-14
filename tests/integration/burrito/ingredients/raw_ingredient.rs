use crate::common::{copy_repo, make_test_conf};

use pankosmia_web::rocket as my_rocket;
use rocket::http::ContentType;
use rocket::http::Status;
use rocket::local::blocking::Client;
use serde_json::json;
use serial_test::serial;

#[test]
#[serial]
fn get_raw_ingredient() {
    let conf = make_test_conf();
    let client = Client::tracked(my_rocket(conf)).unwrap();
    let mut response = client
        .get("/api/burrito/ingredient/raw/_local_/_local_/fr_psle?ipath=3JN.usfm")
        .dispatch();
    assert_eq!(response.status(), Status::NotFound);
    copy_repo("fr_psle", "_local_/_local_");
    response = client
        .get("/api/burrito/ingredient/raw/_local_/_local_/fr_psle?ipath=3JN.usfm")
        .dispatch();
    assert_eq!(response.status(), Status::Ok);
    assert_eq!(response.content_type(), Some(ContentType::Text));
    let response_string = response.into_string().expect("raw ingredient as string");

    assert!(response_string.starts_with("\\id 3JN"));
}

#[test]
#[serial]
fn post_raw_ingredient() {
    let conf = make_test_conf();
    let client = Client::tracked(my_rocket(conf)).unwrap();
    copy_repo("fr_psle", "_local_/_local_");

    //No 2JN
    let mut response = client
        .get("/api/burrito/ingredient/raw/_local_/_local_/fr_psle?ipath=2JN.usfm")
        .dispatch();
    assert_eq!(response.status(), Status::NotFound);

    // Add 2JN
    let payload = json!({"payload": "\\id 2JN\n"}).to_string();
    response = client
        .post("/api/burrito/ingredient/raw/_local_/_local_/fr_psle?ipath=2JN.usfm")
        .header(ContentType::JSON)
        .body(payload)
        .dispatch();
    assert_eq!(response.status(), Status::Ok);

    // 2JN exists!
    response = client
        .get("/api/burrito/ingredient/raw/_local_/_local_/fr_psle?ipath=2JN.usfm")
        .dispatch();
    assert_eq!(response.status(), Status::Ok);
    assert_eq!(response.content_type(), Some(ContentType::Text));
    let response_string = response.into_string().expect("raw ingredient as string");
    assert!(response_string.starts_with("\\id 2JN"));
}
