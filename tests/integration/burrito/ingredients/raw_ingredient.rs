use crate::common::{make_test_conf, copy_repo};

use pankosmia_web::rocket as my_rocket;
use rocket::http::ContentType;
use rocket::http::Status;
use rocket::local::blocking::Client;
use serial_test::serial;

#[test]
#[serial]
fn raw_ingredient() {
    let conf = make_test_conf();
    let client = Client::tracked(my_rocket(conf)).unwrap();
    let mut response = client.get("/api/burrito/ingredient/raw/_local_/_local_/fr_psle?ipath=3JN.usfm").dispatch();
    assert_eq!(response.status(), Status::NotFound);
    copy_repo("fr_psle", "_local_/_local_");
    response = client.get("/api/burrito/ingredient/raw/_local_/_local_/fr_psle?ipath=3JN.usfm").dispatch();
    assert_eq!(response.status(), Status::Ok);
    assert_eq!(response.content_type(), Some(ContentType::Text));
    let response_string = response
        .into_string()
        .expect("raw ingredient as string");

    assert!(response_string.starts_with("\\id 3JN"));
}
