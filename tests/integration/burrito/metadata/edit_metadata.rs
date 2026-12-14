use crate::common::{json_body, make_client, copy_repo};

use rocket::http::{ContentType, Status};
use serde_json::json;
use serial_test::serial;

#[test]
#[serial]
fn edit_metadata() {
    let client = make_client();
    copy_repo("fr_psle", "_local_/_local_");
    let payload = json!({
        "name": "NEW NAME",
        "description": "THIS IS A NEW DESCRIPTION",
        "abbreviation": "NN",
        "language_code": "x-foo",
        "language_name": "Green Fooish",
        "script_direction": "rtl",
        "copyright": "© The Foo Fairies"
    });
    let response = client
        .post("/api/burrito/metadata/edit/_local_/_local_/fr_psle")
        .header(ContentType::JSON)
        .body(payload.to_string())
        .dispatch();
    assert_eq!(response.status(), Status::Ok);

    let response = client
        .get("/api/burrito/metadata/summary/_local_/_local_/fr_psle")
        .dispatch();
    assert_eq!(response.status(), Status::Ok);
    let response_json = json_body(response);
    assert_eq!(response_json["name"].as_str().unwrap(), "NEW NAME");
}
