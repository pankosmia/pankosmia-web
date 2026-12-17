use crate::common::{json_body, make_client};

use rocket::http::{ContentType, Status};
use serde_json::Value;
use serial_test::serial;

const TEMPLATES_DIR: &str = "./test_data/resources/lib/templates/content_templates";
const PRODUCT_RESOURCES_DIR: &str =
    "./test_data/resources/lib/app_resources/product/product_resources";

fn sorted_strings(value: &Value) -> Vec<String> {
    let mut strings: Vec<String> = value
        .as_array()
        .expect("array")
        .iter()
        .map(|v| v.as_str().expect("string").to_string())
        .collect();
    strings.sort();
    strings
}

fn assert_bad_request(path: &str) {
    let client = make_client();
    let response = client.get(path).dispatch();
    assert_eq!(response.status(), Status::BadRequest, "GET {}", path);
}

#[test]
#[serial]
fn list_templates() {
    let client = make_client();
    let response = client.get("/api/content-utils/templates").dispatch();
    assert_eq!(response.status(), Status::Ok);
    assert_eq!(response.content_type(), Some(ContentType::JSON));
    let templates = sorted_strings(&json_body(response));
    for expected in ["text_translation", "audio_translation", "text_stories", "vrs"] {
        assert!(templates.contains(&expected.to_string()), "missing {}", expected);
    }
}

#[test]
#[serial]
fn list_template_filenames() {
    let client = make_client();
    let response = client
        .get("/api/content-utils/template-filenames/text_translation")
        .dispatch();
    assert_eq!(response.status(), Status::Ok);
    assert_eq!(
        sorted_strings(&json_body(response)),
        vec!["book.usfm", "metadata.json"]
    );
}

#[test]
#[serial]
fn list_template_filenames_bad_template() {
    let client = make_client();
    let response = client
        .get("/api/content-utils/template-filenames/no_such_template")
        .dispatch();
    assert_eq!(response.status(), Status::InternalServerError);
}

#[test]
#[serial]
fn template_file() {
    let client = make_client();
    let response = client
        .get("/api/content-utils/template/text_translation/book.usfm")
        .dispatch();
    assert_eq!(response.status(), Status::Ok);
    let expected = std::fs::read_to_string(format!("{}/text_translation/book.usfm", TEMPLATES_DIR))
        .expect("read template");
    assert_eq!(response.into_string().expect("body"), expected);
}

#[test]
#[serial]
fn template_file_bad_names() {
    assert_bad_request("/api/content-utils/template/text_translation/no_such_file.txt");
    assert_bad_request("/api/content-utils/template/no_such_template/book.usfm");
}

#[test]
#[serial]
fn metadata_template() {
    let client = make_client();
    let response = client
        .get("/api/content-utils/metadata-template/text_translation")
        .dispatch();
    assert_eq!(response.status(), Status::Ok);
    // The template contains %%PLACEHOLDERS%%, so it is not valid JSON until filled in
    let expected =
        std::fs::read_to_string(format!("{}/text_translation/metadata.json", TEMPLATES_DIR))
            .expect("read metadata template");
    assert_eq!(response.into_string().expect("body"), expected);
}

#[test]
#[serial]
fn metadata_template_bad_name() {
    assert_bad_request("/api/content-utils/metadata-template/no_such_template");
}

#[test]
#[serial]
fn list_versifications() {
    let client = make_client();
    let response = client.get("/api/content-utils/versifications").dispatch();
    assert_eq!(response.status(), Status::Ok);
    let versifications = sorted_strings(&json_body(response));
    assert_eq!(versifications, vec!["eng", "lxx", "org", "rsc", "rso", "vul"]);
}

#[test]
#[serial]
fn versification() {
    let client = make_client();
    let response = client.get("/api/content-utils/versification/eng").dispatch();
    assert_eq!(response.status(), Status::Ok);
    let expected: Value = serde_json::from_str(
        &std::fs::read_to_string(format!("{}/vrs/eng.json", TEMPLATES_DIR))
            .expect("read versification"),
    )
    .expect("parse versification");
    assert_eq!(json_body(response), expected);
}

#[test]
#[serial]
fn versification_bad_name() {
    assert_bad_request("/api/content-utils/versification/no_such_versification");
}

#[test]
#[serial]
fn product_content() {
    let client = make_client();
    let resource_path = "core-client-remote-repos/organizations/organization.json";
    let response = client
        .get(format!("/api/content-utils/product?resource_path={}", resource_path))
        .dispatch();
    assert_eq!(response.status(), Status::Ok);
    assert_eq!(response.content_type(), Some(ContentType::JSON));
    let expected = std::fs::read(format!("{}/{}", PRODUCT_RESOURCES_DIR, resource_path))
        .expect("read product resource");
    assert_eq!(response.into_bytes().expect("body"), expected);
}

#[test]
#[serial]
fn product_content_bad_paths() {
    assert_bad_request("/api/content-utils/product?resource_path=no_such_file.json");
    assert_bad_request("/api/content-utils/product?resource_path=../product.json");
}
