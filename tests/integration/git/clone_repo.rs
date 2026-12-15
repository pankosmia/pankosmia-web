use crate::common::{json_body, make_test_conf, repo_remotes};
use copy_dir::copy_dir;
use pankosmia_web::rocket as my_rocket;
use rocket::http::Status;
use rocket::local::blocking::Client;
use serde_json::json;
use serial_test::serial;
use std::fs::{create_dir_all, rename};
use std::path::{absolute, Path};

// The endpoint clones from clone_url_base + repo path, so the base points at a local
// directory (inside the git-ignored working dir) holding a "parent" repo.
// The parent is created after the client because making a client empties the working dir.
fn make_client_with_local_parent() -> (Client, String) {
    let parents_dir = absolute("./test_data/working/clone_parents")
        .unwrap()
        .to_str()
        .unwrap()
        .to_string();
    let mut conf = make_test_conf();
    conf["clone_url_base"] = json!(format!("file://{}/", parents_dir));
    let client = Client::tracked(my_rocket(conf)).unwrap();

    let org_dir = format!("{}/local/org", parents_dir);
    let parent_path = format!("{}/fr_psle", org_dir);
    create_dir_all(&org_dir).unwrap();
    copy_dir("./test_data/sources/repos/fr_psle", &parent_path).unwrap();
    rename(format!("{}/_git", parent_path), format!("{}/.git", parent_path)).unwrap();
    (client, parents_dir)
}

#[test]
#[serial]
fn clone_repo() {
    let (client, parents_dir) = make_client_with_local_parent();

    // Net is disabled by default
    let response = client.post("/api/git/clone-repo/local/org/fr_psle").dispatch();
    assert_ne!(response.status(), Status::Ok);
    assert!(!Path::new("./test_data/working/pankosmia_repos/local/org/fr_psle").exists());

    let response = client.post("/api/net/enable").dispatch();
    assert_eq!(response.status(), Status::Ok);

    // Too few path components
    let response = client.post("/api/git/clone-repo/local/org").dispatch();
    assert_eq!(response.status(), Status::BadRequest);

    // Source repo does not exist
    let response = client.post("/api/git/clone-repo/local/org/nope").dispatch();
    assert_eq!(response.status(), Status::BadRequest);

    // Nonexistent branch
    let response = client
        .post("/api/git/clone-repo/local/org/fr_psle?branch=nope")
        .dispatch();
    assert_eq!(response.status(), Status::BadRequest);
    let _ = std::fs::remove_dir_all("./test_data/working/pankosmia_repos/local/org/fr_psle");

    // Clone
    let response = client.post("/api/git/clone-repo/local/org/fr_psle").dispatch();
    assert_eq!(response.status(), Status::Ok);
    assert!(
        Path::new("./test_data/working/pankosmia_repos/local/org/fr_psle/metadata.json").exists()
    );

    // The origin remote points to the parent repo
    let remotes = repo_remotes(&client, "local/org/fr_psle");
    assert_eq!(remotes.len(), 1);
    assert_eq!(remotes[0]["name"].as_str().unwrap(), "origin");
    assert_eq!(
        remotes[0]["url"].as_str().unwrap().trim_end_matches('/'),
        format!("file://{}/local/org/fr_psle", parents_dir)
    );

    // Clean status and a local user
    let status = client.get("/api/git/status/local/org/fr_psle").dispatch();
    assert_eq!(status.status(), Status::Ok);
    assert!(json_body(status)["payload"].as_array().map_or(true, |a| a.is_empty()));
    let repo =
        git2::Repository::open("./test_data/working/pankosmia_repos/local/org/fr_psle").unwrap();
    assert!(repo.config().unwrap().get_string("user.name").is_ok());

    client.post("/api/net/disable").dispatch();
}
