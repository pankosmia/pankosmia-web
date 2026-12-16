use super::json_body;
use super::working_repo_path;
use git2::{Oid, Repository};
use rocket::http::{ContentType, Status};
use rocket::local::blocking::Client;
use serde_json::Value;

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

/// Opens the git repository of a repo in the test working dir, eg "_local_/_local_/fr_psle"
pub(crate) fn open_git_repo(repo_path: &str) -> Repository {
    Repository::open(working_repo_path(repo_path))
        .unwrap_or_else(|e| panic!("open git repo '{}': {}", repo_path, e))
}

/// Id of the commit HEAD points to
pub(crate) fn head_commit_id(repo: &Repository) -> Oid {
    repo.head().unwrap().peel_to_commit().unwrap().id()
}
