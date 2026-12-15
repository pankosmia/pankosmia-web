use crate::common::{json_body, make_client};
use serde_json::to_string;
use serde::Serialize;
use rocket::http::ContentType;
use rocket::http::Status;
use serial_test::serial;

#[derive(Serialize)]
pub struct NewObsContentForm {
    pub content_name: String,
    pub content_abbr: String,
    pub copyright: Option<String>,
    pub content_language_code: String,
    pub content_language_name: Option<String>,
    pub branch_name: Option<String>,
}

#[test]
#[serial]
fn new_obs_resource() {
    let client = make_client();

    let content_form_struct = NewObsContentForm {
        content_name: "TestObs".to_string(),
        content_abbr: "TO".to_string(),
        copyright: Some("© Me".to_string()),
        content_language_code: "fr".to_string(),
        content_language_name: None,
        branch_name: None,
    };
    let payload = to_string(&content_form_struct).expect("NewObsContentForm as string");
    let mut response = client
        .post("/api/git/new-obs-resource")
        .header(ContentType::JSON)
        .body(payload)
        .dispatch();
    assert_eq!(response.status(), Status::Ok);

    response = client.get("/api/burrito/metadata/summaries").dispatch();
    assert_eq!(response.status(), Status::Ok);
    assert_eq!(response.content_type(), Some(ContentType::JSON));
    let response_json = json_body(response);
    assert!(
        response_json
            .as_object()
            .expect("metadata summaries as object")
            .len()
            == 1
    );
}
