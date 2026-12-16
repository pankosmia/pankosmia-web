use crate::common::{
    FR_PSLE, copy_repo, json_body, make_client, post_ingredient_bytes, post_ingredients_delete_dir, post_ingredient_raw, read_test_file,
    working_ingredient_path,
};

use rocket::http::{ContentType, Status};
use serde_json::{Value, json};
use serial_test::serial;
use std::path::Path;

fn list_dir(client: &rocket::local::blocking::Client, ipath: &str) -> (Status, Value) {
    let response = client
        .get(format!("/api/burrito/ingredients/raw/{}?ipath={}", FR_PSLE, ipath))
        .dispatch();
    let status = response.status();
    assert_eq!(response.content_type(), Some(ContentType::JSON));
    (status, json_body(response))
}

#[test]
#[serial]
fn get_raw_ingredients_in_dir() {
    let client = make_client();

    // No repo
    assert_eq!(list_dir(&client, "docs").0, Status::BadRequest);

    copy_repo("fr_psle", "_local_/_local_");
    let v1 = String::from_utf8(read_test_file("test_file_v1.txt")).unwrap();
    let v2 = String::from_utf8(read_test_file("test_file_v2.txt")).unwrap();

    // Missing dir
    assert_eq!(list_dir(&client, "docs").0, Status::BadRequest);

    // Text files are listed by name, subdirectories are not
    assert_eq!(post_ingredient_raw(&client, FR_PSLE, "docs/one.txt", &v1, "").status(), Status::Ok);
    assert_eq!(post_ingredient_raw(&client, FR_PSLE, "docs/two.txt", &v2, "").status(), Status::Ok);
    assert_eq!(post_ingredient_raw(&client, FR_PSLE, "docs/sub/three.txt", &v1, "").status(), Status::Ok);
    let (status, body) = list_dir(&client, "docs");
    assert_eq!(status, Status::Ok);
    assert_eq!(body, json!({"one.txt": v1, "two.txt": v2}));

    // Overwriting makes a bak file, which is listed too
    assert_eq!(post_ingredient_raw(&client, FR_PSLE, "docs/one.txt", &v2, "").status(), Status::Ok);
    let (_, body) = list_dir(&client, "docs");
    assert_eq!(body, json!({"one.txt": v2, "one.txt.bak": v1, "two.txt": v2}));
    // but not with no_bak
    assert_eq!(post_ingredient_raw(&client, FR_PSLE, "docs/two.txt", &v1, "&no_bak").status(), Status::Ok);
    let (_, body) = list_dir(&client, "docs");
    assert_eq!(body, json!({"one.txt": v2, "one.txt.bak": v1, "two.txt": v1}));

    // A file instead of a dir
    assert_eq!(list_dir(&client, "docs/one.txt").0, Status::BadRequest);
}

#[test]
#[serial]
fn get_raw_ingredients_in_dir_with_binary_file_fails() {
    let client = make_client();
    copy_repo("fr_psle", "_local_/_local_");
    let response = post_ingredient_bytes(&client, FR_PSLE, "media/test_audio.mp3", &read_test_file("test_audio_v1.mp3"));
    assert_eq!(response.status(), Status::Ok);
    assert_eq!(list_dir(&client, "media").0, Status::BadRequest);
}

#[test]
#[serial]
fn delete_ingredients_dir() {
    let client = make_client();

    // No repo
    assert_eq!(post_ingredients_delete_dir(&client, FR_PSLE, "docs").status(), Status::BadRequest);

    copy_repo("fr_psle", "_local_/_local_");
    let v1 = String::from_utf8(read_test_file("test_file_v1.txt")).unwrap();
    assert_eq!(post_ingredient_raw(&client, FR_PSLE, "docs/one.txt", &v1, "").status(), Status::Ok);
    assert_eq!(post_ingredient_raw(&client, FR_PSLE, "docs/one.txt", &v1, "").status(), Status::Ok);
    assert_eq!(post_ingredient_raw(&client, FR_PSLE, "docs/sub/two.txt", &v1, "").status(), Status::Ok);
    let response = post_ingredient_bytes(&client, FR_PSLE, "docs/test_audio.mp3", &read_test_file("test_audio_v1.mp3"));
    assert_eq!(response.status(), Status::Ok);
    assert!(Path::new(&working_ingredient_path(FR_PSLE, "docs/one.txt.bak")).exists());

    // A file is not a dir
    assert_eq!(post_ingredients_delete_dir(&client, FR_PSLE, "docs/one.txt").status(), Status::BadRequest);
    assert!(Path::new(&working_ingredient_path(FR_PSLE, "docs/one.txt")).exists());

    // The dir goes, including subdirs and bak files, and no bak of the dir is made
    assert_eq!(post_ingredients_delete_dir(&client, FR_PSLE, "docs").status(), Status::Ok);
    assert!(!Path::new(&working_ingredient_path(FR_PSLE, "docs")).exists());
    assert!(!Path::new(&working_ingredient_path(FR_PSLE, "docs.bak")).exists());
    assert_eq!(list_dir(&client, "docs").0, Status::BadRequest);

    // Already gone
    assert_eq!(post_ingredients_delete_dir(&client, FR_PSLE, "docs").status(), Status::BadRequest);
    // Other ingredients are untouched
    assert!(Path::new(&working_ingredient_path(FR_PSLE, "3JN.usfm")).exists());
}
