mod common;
use common::{make_test_conf, copy_repo};

use pankosmia_web::rocket as my_rocket;
use rocket::http::{ContentType, Status};
use rocket::local::blocking::Client;
use serde_json::{json, Value};
use serial_test::serial;

#[test]
#[serial]
fn edit_metadata() {
    let conf = make_test_conf();
    let client = Client::tracked(my_rocket(conf)).unwrap();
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
    let v: Value = serde_json::from_str(&response.into_string().unwrap()).unwrap();
    assert_eq!(v["name"].as_str().unwrap(), "NEW NAME");
}
