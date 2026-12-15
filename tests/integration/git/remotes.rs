use crate::common::{add_remote, copy_repo, make_client, repo_remotes, working_repo_path};
use serial_test::serial;
use rocket::http::Status;

#[test]
#[serial]
fn remote() {
    let client = make_client();
    copy_repo("fr_psle", "_local_/_local_");

    // No remotes
    let remotes = repo_remotes(&client, "_local_/_local_/fr_psle");
    assert_eq!(remotes.len(), 0);

    // Add a remote
    let remote_url = format!("file://{}", working_repo_path("_local_/_local_/fr_psle"));
    add_remote(&client, "_local_/_local_/fr_psle", "foo", &remote_url);

    // 1 remote
    let remotes = repo_remotes(&client, "_local_/_local_/fr_psle");
    assert_eq!(remotes.len(), 1);
    let first_remote_object = remotes[0].as_object().expect("first remote object");
    assert_eq!(first_remote_object["name"].as_str().expect("remote name"), "foo");
    assert_eq!(first_remote_object["url"].as_str().expect("remote url"), remote_url);
}

#[test]
#[serial]
fn delete_remote() {
    let client = make_client();
    copy_repo("fr_psle", "_local_/_local_");
    let remote_url = format!("file://{}", working_repo_path("_local_/_local_/fr_psle"));
    add_remote(&client, "_local_/_local_/fr_psle", "foo", &remote_url);
    assert_eq!(repo_remotes(&client, "_local_/_local_/fr_psle").len(), 1);

    // Delete the remote
    let response = client
        .post("/api/git/remote/delete/_local_/_local_/fr_psle?remote_name=foo")
        .dispatch();
    assert_eq!(response.status(), Status::Ok);
    assert_eq!(repo_remotes(&client, "_local_/_local_/fr_psle").len(), 0);

    // Deleting a missing remote fails
    let response = client
        .post("/api/git/remote/delete/_local_/_local_/fr_psle?remote_name=foo")
        .dispatch();
    assert_eq!(response.status(), Status::InternalServerError);
}
