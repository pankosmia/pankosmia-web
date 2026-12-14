use crate::common::{add_remote, copy_repo, make_client, repo_remotes, working_repo_path};
use serial_test::serial;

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
