use crate::common::{
    add_remote, copy_repo, head_commit_id, json_body, make_client, open_git_repo, working_repo_path,
};
use git2::build::CheckoutBuilder;
use git2::{Oid, Repository, Signature};
use rocket::http::{ContentType, Status};
use rocket::local::blocking::Client;
use serial_test::serial;
use std::fs::{create_dir_all, read_dir, remove_dir, remove_dir_all, remove_file, rename, write};
use std::path::{Path, PathBuf};

// Remote is a copy of fr_psle placed in <working_dir>/local/org (outside pankosmia_repos, via "..")
// (made bare) because with the file transport clone-repo clones from <working_dir>/<repo_path>. Local is a clone of it.
const REMOTE_PATH: &str = "../local/org/fr_psle";
const LOCAL_PATH: &str = "local/org/fr_psle";

// libgit2 can only push to bare repos over the local transport, so turn the copy into one
fn make_bare(repo_path: &str) {
    let dir = PathBuf::from(working_repo_path(repo_path));
    let git_dir = dir.join(".git");
    for entry in read_dir(&dir).unwrap() {
        let path = entry.unwrap().path();
        if path != git_dir {
            if path.is_dir() {
                remove_dir_all(&path).unwrap();
            } else {
                remove_file(&path).unwrap();
            }
        }
    }
    for entry in read_dir(&git_dir).unwrap() {
        let path = entry.unwrap().path();
        rename(&path, dir.join(path.file_name().unwrap())).unwrap();
    }
    remove_dir(&git_dir).unwrap();
    // Empty dirs are missing from the fixture
    create_dir_all(dir.join("objects/pack")).unwrap();
    Repository::open(&dir)
        .unwrap()
        .config()
        .unwrap()
        .set_bool("core.bare", true)
        .unwrap();
}

fn setup(client: &Client) {
    copy_repo("fr_psle", "../local/org");
    make_bare(REMOTE_PATH);
    let response = client
        .post(format!("/api/git/clone-repo/{}?transport=file", LOCAL_PATH))
        .dispatch();
    assert_eq!(response.status(), Status::Ok);
}

fn push(client: &Client) -> Status {
    push_response(client).status()
}

fn push_response(client: &Client) -> rocket::local::blocking::LocalResponse<'_> {
    client
        .post(format!("/api/git/push/{}", LOCAL_PATH))
        .header(ContentType::JSON)
        .body(r#"{"remote": "origin", "cred_type": "https"}"#)
        .dispatch()
}

fn pull(client: &Client) -> serde_json::Value {
    let response = client
        .post(format!("/api/git/pull-repo/origin/{}", LOCAL_PATH))
        .dispatch();
    assert_eq!(response.status(), Status::Ok);
    json_body(response)
}

fn commit_file(repo: &Repository, file_name: &str, content: &str) -> Oid {
    let parent = repo.head().unwrap().peel_to_commit().unwrap();
    let blob = repo.blob(content.as_bytes()).unwrap();
    let mut builder = repo.treebuilder(Some(&parent.tree().unwrap())).unwrap();
    builder.insert(file_name, blob, 0o100644).unwrap();
    let tree = repo.find_tree(builder.write().unwrap()).unwrap();
    let sig = Signature::now("Test", "test@example.com").unwrap();
    let oid = repo
        .commit(Some("HEAD"), &sig, &sig, "test commit", &tree, &[&parent])
        .unwrap();
    // Keep the index and working tree of non-bare repos in sync with the new commit
    if !repo.is_bare() {
        repo.checkout_head(Some(CheckoutBuilder::new().force())).unwrap();
    }
    oid
}

#[test]
#[serial]
fn push_no_op() {
    let client = make_client();
    setup(&client);
    let before = head_commit_id(&open_git_repo(REMOTE_PATH));
    assert_eq!(push(&client), Status::Ok);
    assert_eq!(head_commit_id(&open_git_repo(REMOTE_PATH)), before);
    assert_eq!(head_commit_id(&open_git_repo(LOCAL_PATH)), before);
}

#[test]
#[serial]
fn push_remote_has_changes() {
    let client = make_client();
    setup(&client);
    let remote_head = commit_file(&open_git_repo(REMOTE_PATH), "remote.txt", "remote");
    // Local is behind: nothing of ours to push, so the remote must be left untouched
    let local_head = head_commit_id(&open_git_repo(LOCAL_PATH));
    assert_ne!(local_head, remote_head);
    assert_eq!(push(&client), Status::Conflict);
    assert_eq!(head_commit_id(&open_git_repo(REMOTE_PATH)), remote_head);
    assert_eq!(head_commit_id(&open_git_repo(LOCAL_PATH)), local_head);
}

#[test]
#[serial]
fn push_not_fast_forward_message() {
    let client = make_client();
    setup(&client);
    commit_file(&open_git_repo(REMOTE_PATH), "remote.txt", "remote");
    let response = push_response(&client);
    assert_eq!(response.status(), Status::Conflict);
    assert_eq!(
        json_body(response)["reason"].as_str().unwrap(),
        "Pull remote changes before pushing."
    );
}

#[test]
#[serial]
fn push_local_has_changes() {
    let client = make_client();
    setup(&client);
    let local_head = commit_file(&open_git_repo(LOCAL_PATH), "local.txt", "local");
    assert_eq!(push(&client), Status::Ok);
    assert_eq!(head_commit_id(&open_git_repo(REMOTE_PATH)), local_head);
}

#[test]
#[serial]
fn push_local_dirty_fails() {
    let client = make_client();
    setup(&client);
    let remote_head = head_commit_id(&open_git_repo(REMOTE_PATH));
    write(
        Path::new(&working_repo_path(LOCAL_PATH)).join("metadata.json"),
        "dirty",
    )
    .unwrap();
    assert_eq!(push(&client), Status::Conflict);
    assert_eq!(head_commit_id(&open_git_repo(REMOTE_PATH)), remote_head);
}

#[test]
#[serial]
fn push_conflicting_changes_fails() {
    let client = make_client();
    setup(&client);
    let remote_head = commit_file(&open_git_repo(REMOTE_PATH), "conflict.txt", "remote");
    let local_head = commit_file(&open_git_repo(LOCAL_PATH), "conflict.txt", "local");
    assert_eq!(push(&client), Status::Conflict);
    assert_eq!(head_commit_id(&open_git_repo(REMOTE_PATH)), remote_head);
    assert_eq!(head_commit_id(&open_git_repo(LOCAL_PATH)), local_head);
}

#[test]
#[serial]
fn push_after_pull_fast_forward() {
    let client = make_client();
    setup(&client);
    let remote_head = commit_file(&open_git_repo(REMOTE_PATH), "remote.txt", "remote");
    assert_eq!(push(&client), Status::Conflict);

    // Pull fast-forwards local, after which there is nothing left to push
    let pulled = pull(&client);
    assert_eq!(pulled["has_conflicts"].as_bool().unwrap(), false);
    assert_eq!(head_commit_id(&open_git_repo(LOCAL_PATH)), remote_head);
    assert_eq!(push(&client), Status::Ok);
    assert_eq!(head_commit_id(&open_git_repo(REMOTE_PATH)), remote_head);
}

#[test]
#[serial]
fn push_after_pull_merge() {
    let client = make_client();
    setup(&client);
    let remote_head = commit_file(&open_git_repo(REMOTE_PATH), "remote.txt", "remote");
    let local_head = commit_file(&open_git_repo(LOCAL_PATH), "local.txt", "local");

    // Diverged, so a direct push is rejected
    assert_eq!(push(&client), Status::Conflict);
    assert_eq!(head_commit_id(&open_git_repo(REMOTE_PATH)), remote_head);

    // Pull merges the non-conflicting changes into a merge commit, which can then be pushed
    let pulled = pull(&client);
    assert_eq!(pulled["has_conflicts"].as_bool().unwrap(), false);
    let local = open_git_repo(LOCAL_PATH);
    let merge_commit = local.head().unwrap().peel_to_commit().unwrap();
    assert_eq!(merge_commit.parent_count(), 2);
    assert!(merge_commit.parent_ids().any(|id| id == local_head));
    assert!(merge_commit.parent_ids().any(|id| id == remote_head));
    assert!(Path::new(&working_repo_path(LOCAL_PATH)).join("remote.txt").exists());
    assert_eq!(push(&client), Status::Ok);
    assert_eq!(head_commit_id(&open_git_repo(REMOTE_PATH)), merge_commit.id());
}

#[test]
#[serial]
fn push_and_pull_http_remote_need_net() {
    let client = make_client();
    setup(&client);
    add_remote(&client, LOCAL_PATH, "web", "https://example.invalid/org/repo");
    let response = client
        .post(format!("/api/git/push/{}", LOCAL_PATH))
        .header(ContentType::JSON)
        .body(r#"{"remote": "web", "cred_type": "https"}"#)
        .dispatch();
    assert_eq!(response.status(), Status::BadRequest);
    assert_eq!(json_body(response)["reason_key"], "offline_mode");
    let response = client
        .post(format!("/api/git/pull-repo/web/{}", LOCAL_PATH))
        .dispatch();
    assert_eq!(response.status(), Status::BadRequest);
    assert_eq!(json_body(response)["reason_key"], "offline_mode");
}
