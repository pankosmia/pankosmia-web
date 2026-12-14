use crate::common::{add_remote, copy_repo, json_body, make_client, repo_status, working_repo_path};
use rocket::http::{ContentType, Status};
use serial_test::serial;

#[test]
#[serial]
fn pull_with_conflict() {
    let client = make_client();
    copy_repo("testVM1", "_local_/_local_");
    copy_repo("testVM2", "_local_/_local_");

    // Add updates remote to testVM1
    let updates_url = format!("file://{}", working_repo_path("_local_/_local_/testVM2"));
    add_remote(&client, "_local_/_local_/testVM1", "updates", &updates_url);

    // Try to pull testVM2 to testVM1 - conflict
    let response = client
        .post("/api/git/pull-repo/updates/_local_/_local_/testVM1")
        .dispatch();
    assert_eq!(response.status(), Status::Ok);
    assert_eq!(response.content_type(), Some(ContentType::JSON));
    assert_eq!(json_body(response)["has_conflicts"].as_bool().unwrap(), true);

    // Check status of repo with conflicts
    let status = repo_status(&client, "_local_/_local_/testVM1");
    let first_response_element = status
        .as_array()
        .expect("status as array")[0]
        .as_object()
        .expect("first status element as object");
    assert_eq!(
        first_response_element["path"]
            .as_str()
            .expect("status path as str"),
        "ingredients/TIT.usfm"
    );
    assert_eq!(
        first_response_element["change_type"]
            .as_str()
            .expect("status change_type as str"),
        "conflicted"
    );
}
