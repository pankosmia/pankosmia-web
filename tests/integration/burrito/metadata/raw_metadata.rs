use crate::common::{make_test_conf, copy_repo};

use pankosmia_web::rocket as my_rocket;
use rocket::http::ContentType;
use rocket::http::Status;
use rocket::local::blocking::Client;
use serde_json;
use serial_test::serial;

#[test]
#[serial]
fn raw_metadata() {
    let conf = make_test_conf();
    let client = Client::tracked(my_rocket(conf)).unwrap();
    let mut response = client.get("/api/burrito/metadata/raw/_local_/_local_/fr_psle").dispatch();
    assert_eq!(response.status(), Status::BadRequest);
    copy_repo("fr_psle", "_local_/_local_");
    response = client.get("/api/burrito/metadata/raw/_local_/_local_/fr_psle").dispatch();
    assert_eq!(response.status(), Status::Ok);
    assert_eq!(response.content_type(), Some(ContentType::JSON));
    let response_string = response
        .into_string()
        .expect("raw metadata as string");
    let response_json = serde_json::from_str::<serde_json::Value>(&response_string)
        .expect("raw metadata as json");
    let response_object = response_json
            .as_object()
            .expect("raw metadata as object #2");
    assert_eq!(response_object["format"].as_str().expect("format as str"), "scripture burrito");
}
