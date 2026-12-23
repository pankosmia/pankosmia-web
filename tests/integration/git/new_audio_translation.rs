use crate::common::{json_body, make_client};
use serde_json::to_string;
use serde::Serialize;
use rocket::http::ContentType;
use rocket::http::Status;
use serial_test::serial;

#[derive(Serialize)]
pub struct NewAudioTranslationContentForm {
    pub content_name: String,
    pub content_abbr: String,
    pub copyright: Option<String>,
    pub content_language_code: String,
    pub content_language_name: Option<String>,
    pub versification: String,
    pub branch_name: Option<String>,
    pub script_direction: Option<String>,
    pub plan: Option<String>,
}

#[test]
#[serial]
fn new_audio_translation() {
    let client = make_client();

    let content_form_struct = NewAudioTranslationContentForm {
        content_name: "TestAudio".to_string(),
        content_abbr: "TA".to_string(),
        copyright: Some("© Me".to_string()),
        content_language_code: "fr".to_string(),
        content_language_name: None,
        versification: "eng".to_string(),
        branch_name: None,
        script_direction: Some("ltr".to_string()),
        plan: None,
    };
    let payload = to_string(&content_form_struct).expect("NewAudioTranslationContentForm as string");
    let mut response = client
        .post("/api/git/new-audio-translation")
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
