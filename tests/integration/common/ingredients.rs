use super::{json_body, working_repo_path};
use rocket::http::{ContentType, Status};
use rocket::local::blocking::{Client, LocalResponse};
use serde_json::Value;

/// Bytes of a file in test_data/sources/files
pub(crate) fn read_test_file(file_name: &str) -> Vec<u8> {
    std::fs::read(format!("./test_data/sources/files/{}", file_name))
        .unwrap_or_else(|e| panic!("read source file '{}': {}", file_name, e))
}

/// MD5 of some bytes, as lowercase hex
pub(crate) fn md5_hex(bytes: &[u8]) -> String {
    format!("{:x}", md5::compute(bytes))
}

/// Absolute path of an ingredient in a repo in the test working dir
pub(crate) fn working_ingredient_path(repo_path: &str, ipath: &str) -> String {
    format!("{}/ingredients/{}", working_repo_path(repo_path), ipath)
}

/// MD5 of the ingredient file on disk, or None if there is no such file
pub(crate) fn ingredient_md5_on_disk(repo_path: &str, ipath: &str) -> Option<String> {
    std::fs::read(working_ingredient_path(repo_path, ipath))
        .ok()
        .map(|b| md5_hex(&b))
}

/// MD5 of the .bak file for an ingredient on disk, or None if there is no .bak file
pub(crate) fn bak_md5_on_disk(repo_path: &str, ipath: &str) -> Option<String> {
    ingredient_md5_on_disk(repo_path, &format!("{}.bak", ipath))
}

/// POST bytes as a multipart form with a single "file" field, to the given url
pub(crate) fn post_multipart_file<'c>(client: &'c Client, url: String, bytes: &[u8]) -> LocalResponse<'c> {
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
pub(crate) fn post_ingredient_bytes<'c>(
    client: &'c Client,
    repo_path: &str,
    ipath: &str,
    bytes: &[u8],
) -> LocalResponse<'c> {
    post_multipart_file(
        client,
        format!("/api/burrito/ingredient/bytes/{}?ipath={}", repo_path, ipath),
        bytes,
    )
}

/// GET /ingredient/bytes, returning the status, content type and body
pub(crate) fn get_ingredient_bytes(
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
pub(crate) fn post_ingredient_raw<'c>(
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

/// POST /ingredient/revert
pub(crate) fn post_ingredient_revert<'c>(client: &'c Client, repo_path: &str, ipath: &str) -> LocalResponse<'c> {
    client
        .post(format!(
            "/api/burrito/ingredient/revert/{}?ipath={}",
            repo_path, ipath
        ))
        .dispatch()
}

/// POST /ingredient/delete, with an optional query suffix such as "&no_bak"
pub(crate) fn post_ingredient_delete<'c>(
    client: &'c Client,
    repo_path: &str,
    ipath: &str,
    options: &str,
) -> LocalResponse<'c> {
    client
        .post(format!(
            "/api/burrito/ingredient/delete/{}?ipath={}{}",
            repo_path, ipath, options
        ))
        .dispatch()
}

/// POST /ingredients/delete, which deletes a directory
pub(crate) fn post_ingredients_delete_dir<'c>(client: &'c Client, repo_path: &str, ipath: &str) -> LocalResponse<'c> {
    client
        .post(format!(
            "/api/burrito/ingredients/delete/{}?ipath={}",
            repo_path, ipath
        ))
        .dispatch()
}

/// GET /paths, the list of non-hidden, non-.bak file paths under the ingredients dir
pub(crate) fn get_paths(client: &Client, repo_path: &str) -> (Status, Value) {
    let response = client
        .get(format!("/api/burrito/paths/{}", repo_path))
        .dispatch();
    let status = response.status();
    assert_eq!(response.content_type(), Some(ContentType::JSON));
    (status, json_body(response))
}
