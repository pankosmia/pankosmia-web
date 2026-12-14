use crate::common::{json_body, make_client, copy_repo};

use rocket::http::ContentType;
use rocket::http::Status;
use serial_test::serial;

#[test]
#[serial]
fn metadata_summary() {
    let client = make_client();
    // let mut response = client.get("/api/burrito/metadata/summary/_local_/_local_/fr_psle").dispatch();
    // assert_eq!(response.status(), Status::NotFound);
    copy_repo("fr_psle", "_local_/_local_");
    let response = client.get("/api/burrito/metadata/summary/_local_/_local_/fr_psle").dispatch();
    assert_eq!(response.status(), Status::Ok);
    assert_eq!(response.content_type(), Some(ContentType::JSON));
    let response_json = json_body(response);
    let response_object = response_json
            .as_object()
            .expect("metadata summary as object #2");
    assert_eq!(response_object["name"].as_str().expect("name as str"), "Pain Sur Les Eaux");
}
