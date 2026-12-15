use crate::common::{copy_repo, json_body, make_client, working_repo_path};
use git2::{Repository, Signature, Time};
use rocket::http::{ContentType, Status};
use serial_test::serial;
use std::fs::create_dir_all;

const REPO_PATH: &str = "local/org/fr_psle";

// Commits an empty-diff child of HEAD at a fixed time, so that ordering does not depend on the test clock
fn commit_at(repo: &Repository, message: &str, epoch: i64) -> String {
    let parent = repo.head().unwrap().peel_to_commit().unwrap();
    let sig = Signature::new("Test", "test@example.com", &Time::new(epoch, 0)).unwrap();
    repo.commit(
        Some("HEAD"),
        &sig,
        &sig,
        message,
        &parent.tree().unwrap(),
        &[&parent],
    )
    .unwrap()
    .to_string()
}

#[test]
#[serial]
fn log_single_commit() {
    let client = make_client();
    copy_repo("fr_psle", "local/org");
    let response = client.get(format!("/api/git/log/{}", REPO_PATH)).dispatch();
    assert_eq!(response.status(), Status::Ok);
    assert_eq!(response.content_type(), Some(ContentType::JSON));
    let log = json_body(response);
    let commits = log.as_array().unwrap();
    assert_eq!(commits.len(), 1);
    assert_eq!(commits[0]["message"].as_str().unwrap().trim(), "Initial commit for tests");
    assert_eq!(commits[0]["id"].as_str().unwrap().len(), 40);
    assert!(!commits[0]["author"].as_str().unwrap().is_empty());
    assert!(!commits[0]["date"].as_str().unwrap().is_empty());
    assert!(commits[0]["epoch"].as_i64().is_some());
}

#[test]
#[serial]
fn log_several_commits_newest_first() {
    let client = make_client();
    copy_repo("fr_psle", "local/org");
    let repo = Repository::open(working_repo_path(REPO_PATH)).unwrap();
    let first = commit_at(&repo, "first", 2_000_000_000);
    let second = commit_at(&repo, "second", 2_000_000_100);

    let response = client.get(format!("/api/git/log/{}", REPO_PATH)).dispatch();
    assert_eq!(response.status(), Status::Ok);
    let log = json_body(response);
    let commits = log.as_array().unwrap();
    assert_eq!(commits.len(), 3);
    assert_eq!(commits[0]["id"].as_str().unwrap(), second);
    assert_eq!(commits[0]["message"].as_str().unwrap().trim(), "second");
    assert_eq!(commits[0]["epoch"].as_i64().unwrap(), 2_000_000_100);
    assert_eq!(commits[1]["id"].as_str().unwrap(), first);
    assert_eq!(commits[2]["message"].as_str().unwrap().trim(), "Initial commit for tests");
}

#[test]
#[serial]
fn log_missing_repo() {
    let client = make_client();
    let response = client.get("/api/git/log/local/org/nope").dispatch();
    assert_eq!(response.status(), Status::BadRequest);
}

#[test]
#[serial]
fn log_repo_without_commits() {
    let client = make_client();
    let path = working_repo_path("local/org/empty");
    create_dir_all(&path).unwrap();
    Repository::init(&path).unwrap();
    let response = client.get("/api/git/log/local/org/empty").dispatch();
    assert_eq!(response.status(), Status::Ok);
    assert!(json_body(response).as_array().unwrap().is_empty());
}
