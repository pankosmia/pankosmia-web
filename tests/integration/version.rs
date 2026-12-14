use crate::common::{json_body, make_client};

use rocket::http::ContentType;
use rocket::http::Status;
use serial_test::serial;

#[test]
#[serial]
fn version() {
    let client = make_client();
    let response = client.get("/api/version").dispatch();
    assert_eq!(response.status(), Status::Ok);
    assert_eq!(response.content_type(), Some(ContentType::JSON));
    let response_json = json_body(response);
    assert_eq!(
        response_json["os"].as_str().expect("response os as str"),
        "linux"
    );
}
