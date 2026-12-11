use crate::common::make_test_conf;
use serde_json::to_string;
use serde::Serialize;
use pankosmia_web::rocket as my_rocket;
use rocket::http::ContentType;
use rocket::http::Status;
use rocket::local::blocking::Client;
use serial_test::serial;

#[derive(Serialize)]
pub struct NewTextTranslationContentForm {
    pub content_name: String,
    pub content_abbr: String,
    pub copyright: Option<String>,
    pub content_language_code: String,
    pub content_language_name: Option<String>,
    pub add_book: bool,
    pub book_code: Option<String>,
    pub book_title: Option<String>,
    pub book_abbr: Option<String>,
    pub add_cv: Option<bool>,
    pub versification: String,
    pub branch_name: Option<String>,
    pub script_direction: Option<String>
}

#[test]
#[serial]
fn new_text_translation() {
    let conf = make_test_conf();
    let client = Client::tracked(my_rocket(conf)).unwrap();

    let content_form_struct = NewTextTranslationContentForm {
        content_name: "TestText".to_string(),
        content_abbr: "TT".to_string(),
        copyright: Some("© Me".to_string()),
        content_language_code: "fr".to_string(),
        content_language_name: None,
        add_book: false,
        book_code: None,
        book_title: None,
        book_abbr: None,
        add_cv: None,
        versification: "eng".to_string(),
        branch_name: None,
        script_direction: Some("ltr".to_string())
    };
    let payload = to_string(&content_form_struct).expect("NewTextTranslationContentForm as string");
    let mut response = client
        .post("/api/git/new-text-translation")
        .header(ContentType::JSON)
        .body(payload)
        .dispatch();
    assert_eq!(response.status(), Status::Ok);

    response = client.get("/api/burrito/metadata/summaries").dispatch();
    assert_eq!(response.status(), Status::Ok);
    assert_eq!(response.content_type(), Some(ContentType::JSON));
    let response_string = response
        .into_string()
        .expect("summaries response as string");
    let response_json = serde_json::from_str::<serde_json::Value>(&response_string)
        .expect("summaries response as json");
    assert!(
        response_json
            .as_object()
            .expect("metadata summaries as object")
            .len()
            == 1
    );
}
