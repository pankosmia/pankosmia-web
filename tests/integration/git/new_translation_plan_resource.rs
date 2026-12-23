use crate::common::{get_raw_metadata, json_body, make_client, read_test_file};
use rocket::local::blocking::Client;
use serde_json::{json, Value};
use serde_json::to_string;
use serde::Serialize;
use rocket::http::ContentType;
use rocket::http::Status;
use serial_test::serial;

#[derive(Serialize)]
pub struct NewTranslationPlanContentForm {
    pub content_name: String,
    pub content_abbr: String,
    pub copyright: Option<String>,
    pub content_language_code: String,
    pub content_language_name: Option<String>,
    pub versification: Option<String>,
    pub branch_name: Option<String>,
    pub plan: Option<String>,
    pub script_direction: Option<String>,
}

fn create_plan_resource(client: &Client, plan: Option<String>) {
    let content_form_struct = NewTranslationPlanContentForm {
        content_name: "TestPlan".to_string(),
        content_abbr: "TP".to_string(),
        copyright: Some("© Me".to_string()),
        content_language_code: "fr".to_string(),
        content_language_name: None,
        versification: Some("eng".to_string()),
        branch_name: None,
        plan,
        script_direction: Some("ltr".to_string()),
    };
    let payload = to_string(&content_form_struct).expect("NewTranslationPlanContentForm as string");
    let response = client
        .post("/api/git/new-translation-plan-resource")
        .header(ContentType::JSON)
        .body(payload)
        .dispatch();
    assert_eq!(response.status(), Status::Ok);
}

fn assert_one_summary(client: &Client) {
    let response = client.get("/api/burrito/metadata/summaries").dispatch();
    assert_eq!(response.status(), Status::Ok);
    assert_eq!(response.content_type(), Some(ContentType::JSON));
    let response_json = json_body(response);
    assert_eq!(response_json.as_object().expect("metadata summaries as object").len(), 1);
}

#[test]
#[serial]
fn new_translation_plan_resource() {
    let client = make_client();
    create_plan_resource(&client, None);
    assert_one_summary(&client);
    let metadata: Value = get_raw_metadata(&client, "_local_/_local_/TP");
    assert_eq!(metadata["type"]["flavorType"]["currentScope"], json!({}));
}

#[test]
#[serial]
fn new_translation_plan_resource_with_plan() {
    let client = make_client();
    let plan = String::from_utf8(read_test_file("translation_plan_johns.json")).expect("plan as string");
    create_plan_resource(&client, Some(plan));
    assert_one_summary(&client);
    let metadata: Value = get_raw_metadata(&client, "_local_/_local_/TP");
    assert_eq!(metadata["type"]["flavorType"]["currentScope"], json!({"1JN": {}, "2JN": {}, "3JN": {}}));
    assert!(metadata["ingredients"]["ingredients/plan.json"].is_object());
}
