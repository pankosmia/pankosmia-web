use crate::common::{json_body, make_client, copy_repo};

use rocket::http::ContentType;
use rocket::http::Status;
use serial_test::serial;

#[test]
#[serial]
fn raw_metadata() {
    let client = make_client();
    let mut response = client.get("/api/burrito/metadata/raw/_local_/_local_/fr_psle").dispatch();
    assert_eq!(response.status(), Status::BadRequest);
    copy_repo("fr_psle", "_local_/_local_");
    response = client.get("/api/burrito/metadata/raw/_local_/_local_/fr_psle").dispatch();
    assert_eq!(response.status(), Status::Ok);
    assert_eq!(response.content_type(), Some(ContentType::JSON));
    let response_json = json_body(response);
    let response_object = response_json
            .as_object()
            .expect("raw metadata as object #2");
    assert_eq!(response_object["format"].as_str().expect("format as str"), "scripture burrito");
}
