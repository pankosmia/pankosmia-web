use copy_dir::copy_dir;
use pankosmia_web::rocket as my_rocket;
use rocket::http::{ContentType, Status};
use rocket::local::blocking::{Client, LocalResponse};
use serde_json::Value;
use std::fs::{File, create_dir_all};
use std::io::BufReader;
use std::path::{Path, absolute};

pub(crate) const FR_PSLE: &str = "_local_/_local_/fr_psle";

pub(crate) fn make_test_conf() -> Value {
    let conf_path = absolute("./test_data/test_config.json").unwrap();
    let file = match File::open(&conf_path) {
        Ok(f) => f,
        Err(e) => {
            panic!("Could not open conf file {:?}: {}", &conf_path, e);
        }
    };
    let reader = BufReader::new(file);
    let conf_json = serde_json::from_reader(reader).unwrap();
    conf_json
}

pub(crate) fn copy_repo(repo_name: &str, dest_parent: &str) -> () {
    let repo_path = format!("./test_data/sources/repos/{}", &repo_name);
    let destination_path_parent = format!("./test_data/working/pankosmia_repos/{}", &dest_parent);
    let destination_path = format!("{}/{}", &destination_path_parent, &repo_name);

    // Maybe create parent dirs
    create_dir_all(&destination_path_parent).expect("create_dir_all in copy_repo");

    // Copy repo
    match copy_dir(&repo_path, &destination_path) {
        Ok(_) => {}
        Err(e) => panic!(
            "copy_repo from '{}' to '{}': {}",
            &repo_path, &destination_path, e
        ),
    };

    // If _git directory exists, change it to .git (workaround to avoid nested repo confusion)
    let protogit_path = format!("{}/{}", &destination_path, "_git");
    if Path::new(&protogit_path).exists() {
        let git_path = format!("{}/{}", &destination_path, ".git");
        match std::fs::rename(&protogit_path, &git_path) {
            Ok(_) => {}
            Err(e) => panic!(
                "rename of _git to .git in copy_repo from '{}' to '{}': {}",
                &repo_path, &destination_path, e
            ),
        };
    }
}

pub(crate) fn make_client() -> Client {
    Client::tracked(my_rocket(make_test_conf())).unwrap()
}

pub(crate) fn json_body(response: LocalResponse) -> Value {
    let response_string = response.into_string().expect("response as string");
    serde_json::from_str::<Value>(&response_string).expect("response as json")
}

/// Absolute path of a repo in the test working dir, eg "_local_/_local_/fr_psle"
pub(crate) fn working_repo_path(repo_path: &str) -> String {
    absolute(format!("./test_data/working/pankosmia_repos/{}", repo_path))
        .unwrap()
        .into_os_string()
        .into_string()
        .unwrap()
}

/// GET git status for repo_path, eg "_local_/_local_/fr_psle"
pub(crate) fn repo_status(client: &Client, repo_path: &str) -> Value {
    let response = client
        .get(format!("/api/git/status/{}", repo_path))
        .dispatch();
    assert_eq!(response.status(), Status::Ok);
    assert_eq!(response.content_type(), Some(ContentType::JSON));
    json_body(response)
}

/// GET git remotes for repo_path, eg "_local_/_local_/fr_psle"
pub(crate) fn repo_remotes(client: &Client, repo_path: &str) -> Vec<Value> {
    let response = client
        .get(format!("/api/git/remotes/{}", repo_path))
        .dispatch();
    assert_eq!(response.status(), Status::Ok);
    json_body(response)["payload"]["remotes"]
        .as_array()
        .expect("remotes as array")
        .clone()
}

/// POST a new remote for repo_path, eg "_local_/_local_/fr_psle"
pub(crate) fn add_remote(client: &Client, repo_path: &str, remote_name: &str, remote_url: &str) {
    let response = client
        .post(format!(
            "/api/git/remote/add/{}?remote_name={}&remote_url={}",
            repo_path, remote_name, remote_url
        ))
        .dispatch();
    assert_eq!(response.status(), Status::Ok);
}

/// Bytes of a file in test_data/sources/files
pub(crate) fn source_file(file_name: &str) -> Vec<u8> {
    std::fs::read(format!("./test_data/sources/files/{}", file_name))
        .unwrap_or_else(|e| panic!("read source file '{}': {}", file_name, e))
}

/// MD5 checksum of some bytes, as lowercase hex
pub(crate) fn checksum(bytes: &[u8]) -> String {
    format!("{:x}", md5::compute(bytes))
}

/// Absolute path of an ingredient in a repo in the test working dir
pub(crate) fn working_ingredient_path(repo_path: &str, ipath: &str) -> String {
    format!("{}/ingredients/{}", working_repo_path(repo_path), ipath)
}

/// Checksum of the ingredient file on disk, or None if there is no such file
pub(crate) fn disk_checksum(repo_path: &str, ipath: &str) -> Option<String> {
    std::fs::read(working_ingredient_path(repo_path, ipath))
        .ok()
        .map(|b| checksum(&b))
}

/// Checksum of the .bak file for an ingredient on disk, or None if there is no .bak file
pub(crate) fn bak_checksum(repo_path: &str, ipath: &str) -> Option<String> {
    disk_checksum(repo_path, &format!("{}.bak", ipath))
}

/// POST bytes as a multipart file upload to the given url
pub(crate) fn post_multipart<'c>(client: &'c Client, url: String, bytes: &[u8]) -> LocalResponse<'c> {
    let boundary = "ingredienttestboundary";
    let mut body = format!(
        "--{}\r\nContent-Disposition: form-data; name=\"file\"; filename=\"upload.bin\"\r\nContent-Type: application/octet-stream\r\n\r\n",
        boundary
    )
    .into_bytes();
    body.extend_from_slice(bytes);
    body.extend_from_slice(format!("\r\n--{}--\r\n", boundary).as_bytes());
    client
        .post(url)
        .header(ContentType::new("multipart", "form-data").with_params(("boundary", boundary)))
        .body(body)
        .dispatch()
}

/// POST bytes as a multipart file upload to /ingredient/bytes
pub(crate) fn post_bytes<'c>(
    client: &'c Client,
    repo_path: &str,
    ipath: &str,
    bytes: &[u8],
) -> LocalResponse<'c> {
    post_multipart(
        client,
        format!("/api/burrito/ingredient/bytes/{}?ipath={}", repo_path, ipath),
        bytes,
    )
}

/// GET /ingredient/bytes, returning the status, content type and body
pub(crate) fn get_bytes(
    client: &Client,
    repo_path: &str,
    ipath: &str,
) -> (Status, Option<ContentType>, Vec<u8>) {
    let response = client
        .get(format!(
            "/api/burrito/ingredient/bytes/{}?ipath={}",
            repo_path, ipath
        ))
        .dispatch();
    let status = response.status();
    let content_type = response.content_type();
    (status, content_type, response.into_bytes().unwrap_or_default())
}

/// POST text to /ingredient/raw, with an optional query suffix such as "&no_bak"
pub(crate) fn post_raw<'c>(
    client: &'c Client,
    repo_path: &str,
    ipath: &str,
    text: &str,
    options: &str,
) -> LocalResponse<'c> {
    client
        .post(format!(
            "/api/burrito/ingredient/raw/{}?ipath={}{}",
            repo_path, ipath, options
        ))
        .header(ContentType::JSON)
        .body(serde_json::json!({ "payload": text }).to_string())
        .dispatch()
}

/// POST with no body, eg for revert, delete and copy
pub(crate) fn post_empty<'c>(client: &'c Client, url: String) -> LocalResponse<'c> {
    client.post(url).dispatch()
}
