use crate::common::{copy_repo, make_test_conf};
use pankosmia_web::rocket as my_rocket;
use rocket::http::{ContentType, Status};
use rocket::local::blocking::Client;
use serial_test::serial;

#[test]
#[serial]
fn status() {
    let conf = make_test_conf();
    let client = Client::tracked(my_rocket(conf)).unwrap();
    copy_repo("fr_psle", "_local_/_local_");

    // No changes
    let response = client
        .get("/api/git/status/_local_/_local_/fr_psle")
        .dispatch();
    assert_eq!(response.status(), Status::Ok);
    assert_eq!(response.content_type(), Some(ContentType::JSON));
    let response_string = response.into_string().expect("status response as string");
    let response_json = serde_json::from_str::<serde_json::Value>(&response_string)
        .expect("status response as json");
    let response_array = response_json.as_array().expect("status as array");
    assert_eq!(response_array.len(), 0);
}
