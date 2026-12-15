use crate::common::{json_body, make_client};
use serde_json::to_string;
use serde::Serialize;
use rocket::http::ContentType;
use rocket::http::Status;
use serial_test::serial;

#[derive(Serialize)]
pub struct NewBcvResourceContentForm {
    pub content_name: String,
    pub content_abbr: String,
    pub copyright: Option<String>,
    pub tsv_type: String,
    pub content_language_code: String,
    pub content_language_name: Option<String>,
    pub add_book: bool,
    pub book_code: Option<String>,
    pub book_title: Option<String>,
    pub book_abbr: Option<String>,
    pub versification: Option<String>,
    pub branch_name: Option<String>,
    pub script_direction: Option<String>,
}

#[test]
#[serial]
fn new_bcv_resource() {
    let client = make_client();

    let content_form_struct = NewBcvResourceContentForm {
        content_name: "TestNotes".to_string(),
        content_abbr: "TN".to_string(),
        copyright: Some("© Me".to_string()),
        tsv_type: "tn".to_string(),
        content_language_code: "fr".to_string(),
        content_language_name: None,
        add_book: false,
        book_code: None,
        book_title: None,
        book_abbr: None,
        versification: Some("eng".to_string()),
        branch_name: None,
        script_direction: Some("ltr".to_string()),
    };
    let payload = to_string(&content_form_struct).expect("NewBcvResourceContentForm as string");
    let mut response = client
        .post("/api/git/new-bcv-resource")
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
