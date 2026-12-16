use crate::common::{
    FR_PSLE, copy_repo, json_body, make_client, post_bytes, post_empty, post_raw, source_file,
    working_ingredient_path, working_repo_path,
};

use rocket::http::{ContentType, Status};
use rocket::local::blocking::Client;
use serde_json::Value;
use serial_test::serial;
use std::time::{SystemTime, UNIX_EPOCH};

fn get_paths(client: &Client, repo_path: &str) -> (Status, Value) {
    let response = client
        .get(format!("/api/burrito/paths/{}", repo_path))
        .dispatch();
    let status = response.status();
    assert_eq!(response.content_type(), Some(ContentType::JSON));
    (status, json_body(response))
}

fn get_paths_info(client: &Client, repo_path: &str) -> (Status, Value) {
    let response = client
        .get(format!("/api/burrito/paths-info/{}", repo_path))
        .dispatch();
    let status = response.status();
    assert_eq!(response.content_type(), Some(ContentType::JSON));
    (status, json_body(response))
}

fn sorted_paths(body: &Value) -> Vec<String> {
    let mut paths: Vec<String> = body
        .as_array()
        .expect("paths as array")
        .iter()
        .map(|p| p.as_str().expect("path as string").to_string())
        .collect();
    paths.sort();
    paths
}

fn sorted_info_paths(body: &Value) -> Vec<String> {
    let mut paths: Vec<String> = body
        .as_array()
        .expect("paths-info as array")
        .iter()
        .map(|p| p["path"].as_str().expect("path as string").to_string())
        .collect();
    paths.sort();
    paths
}

#[test]
#[serial]
fn get_paths_of_repo() {
    let client = make_client();

    // No repo
    let (status, body) = get_paths(&client, FR_PSLE);
    assert_eq!(status, Status::NotFound);
    assert_eq!(body["reason_key"], "repo_not_located");

    copy_repo("fr_psle", "_local_/_local_");
    let (status, body) = get_paths(&client, FR_PSLE);
    assert_eq!(status, Status::Ok);
    assert_eq!(sorted_paths(&body), vec!["3JN.usfm", "LICENSE.md", "vrs.json"]);

    // Repo without an ingredients dir gives an empty list
    std::fs::remove_dir_all(working_repo_path(FR_PSLE) + "/ingredients").unwrap();
    let (status, body) = get_paths(&client, FR_PSLE);
    assert_eq!(status, Status::Ok);
    assert_eq!(body, serde_json::json!([]));
    let (status, body) = get_paths_info(&client, FR_PSLE);
    assert_eq!(status, Status::Ok);
    assert_eq!(body, serde_json::json!([]));

    // Bad repo path
    let (status, _) = get_paths(&client, "_local_/../fr_psle");
    assert_eq!(status, Status::BadRequest);
}

#[test]
#[serial]
fn get_paths_includes_nested_files_and_ignores_bak_and_hidden() {
    let client = make_client();
    copy_repo("fr_psle", "_local_/_local_");
    let (txt, mp3) = (source_file("test_file_v1.txt"), source_file("test_audio_v1.mp3"));

    // Nested files, and overwrites which make .bak files
    assert_eq!(post_bytes(&client, FR_PSLE, "media/test_file.txt", &txt).status(), Status::Ok);
    assert_eq!(post_bytes(&client, FR_PSLE, "media/test_file.txt", &txt).status(), Status::Ok);
    assert_eq!(post_bytes(&client, FR_PSLE, "media/sub/test_audio.mp3", &mp3).status(), Status::Ok);
    // Hidden files and dirs cannot be created via the API, so write them directly
    for hidden in [".hidden.txt", "media/.hidden.txt", ".hidden_dir/file.txt", "media/.hidden_dir/file.txt"] {
        let path = working_ingredient_path(FR_PSLE, hidden);
        std::fs::create_dir_all(std::path::Path::new(&path).parent().unwrap()).unwrap();
        std::fs::write(path, &txt).unwrap();
    }

    let expected = vec![
        "3JN.usfm",
        "LICENSE.md",
        "media/sub/test_audio.mp3",
        "media/test_file.txt",
        "vrs.json",
    ];
    let (_, body) = get_paths(&client, FR_PSLE);
    assert_eq!(sorted_paths(&body), expected);
    let (_, body) = get_paths_info(&client, FR_PSLE);
    assert_eq!(sorted_info_paths(&body), expected);

    // A deleted file with .bak is no longer listed; a no_bak post makes no .bak
    let response = post_empty(
        &client,
        format!("/api/burrito/ingredient/delete/{}?ipath=media/test_file.txt", FR_PSLE),
    );
    assert_eq!(response.status(), Status::Ok);
    assert_eq!(post_raw(&client, FR_PSLE, "new.txt", "hello", "&no_bak").status(), Status::Ok);
    let (_, body) = get_paths(&client, FR_PSLE);
    assert_eq!(
        sorted_paths(&body),
        vec!["3JN.usfm", "LICENSE.md", "media/sub/test_audio.mp3", "new.txt", "vrs.json"]
    );
}

#[test]
#[serial]
fn get_paths_info_of_repo() {
    let client = make_client();

    // No repo
    let (status, body) = get_paths_info(&client, FR_PSLE);
    assert_eq!(status, Status::NotFound);
    assert_eq!(body["reason_key"], "repo_not_located");

    copy_repo("fr_psle", "_local_/_local_");
    let (txt, mp3) = (source_file("test_file_v1.txt"), source_file("test_audio_v1.mp3"));
    assert_eq!(post_bytes(&client, FR_PSLE, "media/test_file.txt", &txt).status(), Status::Ok);
    assert_eq!(post_bytes(&client, FR_PSLE, "media/test_audio.mp3", &mp3).status(), Status::Ok);

    let now = SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_secs();
    let (status, body) = get_paths_info(&client, FR_PSLE);
    assert_eq!(status, Status::Ok);
    let find = |path: &str| -> &Value {
        body.as_array()
            .unwrap()
            .iter()
            .find(|p| p["path"] == path)
            .unwrap_or_else(|| panic!("no entry for {}", path))
    };
    // Sizes match the uploaded files
    assert_eq!(find("media/test_file.txt")["size"], txt.len());
    assert_eq!(find("media/test_audio.mp3")["size"], mp3.len());
    // Sizes of repo files match the files on disk
    let license_size = std::fs::metadata("./test_data/sources/repos/fr_psle/ingredients/LICENSE.md")
        .unwrap()
        .len();
    assert_eq!(find("LICENSE.md")["size"], license_size);
    // Uploaded files were modified just now
    let modified = find("media/test_file.txt")["modified_epoch"].as_u64().unwrap();
    assert!(modified <= now + 5 && modified + 60 >= now, "modified {} now {}", modified, now);

    // Bad repo path
    let (status, _) = get_paths_info(&client, "_local_/../fr_psle");
    assert_eq!(status, Status::BadRequest);
}
