use crate::common::{json_body, make_client, working_repo_path};
use serde_json::to_string;
use serde::Serialize;
use rocket::http::ContentType;
use rocket::http::Status;
use serial_test::serial;

#[derive(Serialize)]
pub struct NewPrintSpecContentForm {
    pub content_name: String,
    pub content_abbr: String,
    pub copyright: Option<String>,
    pub content_language_code: String,
    pub content_language_name: Option<String>,
    pub branch_name: Option<String>,
    pub spec: Option<String>,
    pub script_direction: Option<String>,
}

#[test]
#[serial]
fn new_print_spec_resource() {
    let client = make_client();

    let content_form_struct = NewPrintSpecContentForm {
        content_name: "TestPrintSpec".to_string(),
        content_abbr: "TPS".to_string(),
        copyright: Some("© Me".to_string()),
        content_language_code: "fr".to_string(),
        content_language_name: None,
        branch_name: None,
        spec: None,
        script_direction: Some("ltr".to_string()),
    };
    let payload = to_string(&content_form_struct).expect("NewPrintSpecContentForm as string");
    let mut response = client
        .post("/api/git/new-print-spec-resource")
        .header(ContentType::JSON)
        .body(payload)
        .dispatch();
    assert_eq!(response.status(), Status::Ok);

    // The spec is written where the metadata says it is
    let spec_path = format!("{}/ingredients/spec.json", working_repo_path("_local_/_local_/TPS"));
    assert!(std::path::Path::new(&spec_path).is_file());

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
