use crate::common::{json_body, make_client, copy_repo};

use rocket::http::ContentType;
use rocket::http::Status;
use serial_test::serial;

#[test]
#[serial]
fn metadata_summaries() {
    let client = make_client();
    let mut response = client.get("/api/burrito/metadata/summaries").dispatch();
    assert_eq!(response.status(), Status::Ok);
    assert_eq!(response.content_type(), Some(ContentType::JSON));
    let mut response_json = json_body(response);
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
    response_json = json_body(response);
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
