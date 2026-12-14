use crate::common::{copy_repo, make_client};

use rocket::http::Status;
use serial_test::serial;

#[test]
#[serial]
fn delete_ingredient() {
    let client = make_client();
    copy_repo("fr_psle", "_local_/_local_");
    let mut response = client
        .get("/api/burrito/ingredient/raw/_local_/_local_/fr_psle?ipath=3JN.usfm")
        .dispatch();
    assert_eq!(response.status(), Status::Ok);
    response = client
        .post("/api/burrito/ingredient/delete/_local_/_local_/fr_psle?ipath=3JN.usfm")
        .dispatch();
    assert_eq!(response.status(), Status::Ok);
    response = client
        .get("/api/burrito/ingredient/raw/_local_/_local_/fr_psle?ipath=3JN.usfm")
        .dispatch();
    assert_eq!(response.status(), Status::NotFound);
}
