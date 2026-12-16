use crate::common::{copy_repo, get_metadata_summary, get_raw_metadata, make_client, working_repo_path};
use rocket::http::{ContentType, Status};
use rocket::local::blocking::Client;
use serde_json::json;
use serial_test::serial;
use std::path::Path;

const REPO: &str = "_local_/_local_/en_testbcv";

fn add_book(client: &Client, book_code: &str) -> Status {
    let payload = json!({
        "book_code": book_code,
        "book_title": "Test title",
        "book_abbr": "Tt",
        "vrs_name": null
    });
    client
        .post(format!("/api/git/new-bcv-resource-book/{}", REPO))
        .header(ContentType::JSON)
        .body(payload.to_string())
        .dispatch()
        .status()
}

fn book_codes(client: &Client) -> Vec<String> {
    get_metadata_summary(client, REPO)["book_codes"]
        .as_array()
        .expect("book_codes as array")
        .iter()
        .map(|c| c.as_str().expect("book code").to_string())
        .collect()
}

#[test]
#[serial]
fn new_bcv_resource_book() {
    let client = make_client();
    copy_repo("en_testbcv", "_local_/_local_");
    assert_eq!(book_codes(&client), vec!["TIT"]);

    // Add a book
    assert_eq!(add_book(&client, "PHM"), Status::Ok);
    let new_book_path = format!("{}/ingredients/PHM.tsv", working_repo_path(REPO));
    assert!(Path::new(&new_book_path).is_file());
    let metadata = get_raw_metadata(&client, REPO);
    assert!(metadata["ingredients"]["ingredients/PHM.tsv"].is_object());
    assert!(metadata["ingredients"]["ingredients/TIT.tsv"].is_object());
    let scope = &metadata["type"]["flavorType"]["currentScope"];
    assert!(scope["PHM"].is_array());
    assert!(scope["TIT"].is_array());
    let mut codes = book_codes(&client);
    codes.sort();
    assert_eq!(codes, vec!["PHM", "TIT"]);

    // Adding a book that is already in the repo fails and changes nothing
    let metadata_before = get_raw_metadata(&client, REPO);
    assert_eq!(add_book(&client, "PHM"), Status::BadRequest);
    assert_eq!(add_book(&client, "TIT"), Status::BadRequest);
    assert_eq!(get_raw_metadata(&client, REPO), metadata_before);
}
