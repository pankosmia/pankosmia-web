use crate::common::make_test_conf;
use pankosmia_web::rocket as my_rocket;
use rocket::http::ContentType;
use rocket::http::Status;
use rocket::local::blocking::Client;
use serde::Serialize;
use serde_json::to_string;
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
    pub script_direction: Option<String>,
}

#[derive(Serialize)]
pub struct AddCommitForm {
    commit_message: String,
}

#[test]
#[serial]
fn create_add_and_commit() {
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
        script_direction: Some("ltr".to_string()),
    };
    let mut payload =
        to_string(&content_form_struct).expect("NewTextTranslationContentForm as string");
    let mut response = client
        .post("/api/git/new-text-translation")
        .header(ContentType::JSON)
        .body(payload)
        .dispatch();
    assert_eq!(response.status(), Status::Ok);

    let commit_struct = AddCommitForm {
        commit_message: "Committed!".to_string(),
    };
    payload = to_string(&commit_struct).expect("AddCommitForm as string");
    response = client
        .post("/api/git/add-and-commit/_local_/_local_/TT")
        .header(ContentType::JSON)
        .body(payload)
        .dispatch();
    assert_eq!(response.status(), Status::Ok);
}
