mod common;
use common::{make_test_conf, copy_repo};

use pankosmia_web::rocket as my_rocket;
use rocket::http::ContentType;
use rocket::http::Status;
use rocket::local::blocking::Client;
use serde_json;
use serial_test::serial;

#[test]
#[serial]
fn metadata_summaries() {
    let conf = make_test_conf();
    let client = Client::tracked(my_rocket(conf)).unwrap();
    let mut response = client.get("/api/burrito/metadata/summaries").dispatch();
    assert_eq!(response.status(), Status::Ok);
    assert_eq!(response.content_type(), Some(ContentType::JSON));
    let mut response_string = response
        .into_string()
        .expect("summaries response as string");
    let mut response_json = serde_json::from_str::<serde_json::Value>(&response_string)
        .expect("summaries response as json");
    assert!(
        response_json
            .as_object()
            .expect("metadata summaries as object")
            .len()
            == 0
    );
    copy_repo("fr_psle", "_local_/_local_");
    response = client.get("/api/burrito/metadata/summaries").dispatch();
    assert_eq!(response.status(), Status::Ok);
    assert_eq!(response.content_type(), Some(ContentType::JSON));
    response_string = response
        .into_string()
        .expect("summaries response as string");
    response_json = serde_json::from_str::<serde_json::Value>(&response_string)
        .expect("summaries response as json");
    let response_object = response_json
            .as_object()
            .expect("metadata summaries as object #2");
    assert!(
        response_object
            .len()
            == 1
    );
    assert!(response_object["_local_/_local_/fr_psle"].as_object().is_some());
}
