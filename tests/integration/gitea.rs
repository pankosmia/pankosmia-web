//! Tests that call a real remote Gitea server. They are ignored by default.
//! Run them with: cargo test --test integration gitea -- --ignored

use crate::common::{json_body, make_client};

use rocket::http::Status;
use rocket::local::blocking::Client;
use serde_json::Value;
use serial_test::serial;

const SERVER: &str = "git.door43.org";
const ORG: &str = "BurritoTruck";
const REPO: &str = "fr_psle";
const USER: &str = "markhowe";

/// A client with the net enabled; the net is disabled again on drop
/// so that other tests are not affected by the global net state.
struct OnlineClient(Client);

impl OnlineClient {
    fn new() -> Self {
        let client = make_client();
        let status = client.post("/api/net/enable").dispatch().status();
        assert_eq!(status, Status::Ok);
        OnlineClient(client)
    }

    fn get_json(&self, path: &str) -> Value {
        let response = self.0.get(path.to_string()).dispatch();
        assert_eq!(response.status(), Status::Ok, "GET {}", path);
        json_body(response)
    }
}

impl Drop for OnlineClient {
    fn drop(&mut self) {
        self.0.post("/api/net/disable").dispatch();
    }
}

fn has_fr_psle(records: &Value) -> bool {
    records
        .as_array()
        .expect("records as array")
        .iter()
        .any(|r| r["name"] == REPO)
}

#[test]
#[serial]
#[ignore = "requires network access to a remote Gitea server"]
fn remote_repos_lists_org_repos() {
    let client = OnlineClient::new();
    let records = client.get_json(&format!("/api/gitea/remote-repos/{}/{}", SERVER, ORG));
    assert!(has_fr_psle(&records), "{} not found in {}", REPO, ORG);
    let record = records
        .as_array()
        .unwrap()
        .iter()
        .find(|r| r["name"] == REPO)
        .unwrap();
    assert_eq!(record["language_code"], "fr");
}

#[test]
#[serial]
#[ignore = "requires network access to a remote Gitea server"]
fn remote_repo_search_finds_repo() {
    let client = OnlineClient::new();
    let records = client.get_json(&format!(
        "/api/gitea/remote-repo-search/{}?query={}",
        SERVER, REPO
    ));
    assert!(has_fr_psle(&records), "{} not found by search", REPO);
}

#[test]
#[serial]
#[ignore = "requires network access to a remote Gitea server"]
fn remote_repo_branches_includes_master() {
    let client = OnlineClient::new();
    let branches = client.get_json(&format!(
        "/api/gitea/remote-repos/{}/{}/{}/branches",
        SERVER, ORG, REPO
    ));
    assert!(
        branches
            .as_array()
            .expect("branches as array")
            .iter()
            .any(|b| b == "master"),
        "master not in {}",
        branches
    );
}

#[test]
#[serial]
#[ignore = "requires network access to a remote Gitea server"]
fn users_finds_matching_user() {
    let client = OnlineClient::new();
    let users = client.get_json(&format!("/api/gitea/users/{}?query={}", SERVER, ORG));
    assert!(
        users
            .as_array()
            .expect("users as array")
            .iter()
            .all(|u| u["name"].is_string()),
        "unexpected users shape: {}",
        users
    );
}

#[test]
#[serial]
#[ignore = "requires network access to a remote Gitea server"]
fn users_short_query_returns_empty_list() {
    let client = OnlineClient::new();
    let users = client.get_json(&format!("/api/gitea/users/{}?query=a", SERVER));
    assert_eq!(users, serde_json::json!([]));
}

#[test]
#[serial]
#[ignore = "requires network access to a remote Gitea server"]
fn orgs_includes_burrito_truck() {
    let client = OnlineClient::new();
    let orgs = client.get_json(&format!("/api/gitea/orgs/{}", SERVER));
    assert!(
        orgs.as_array()
            .expect("orgs as array")
            .iter()
            .any(|o| o == ORG),
        "{} not in orgs",
        ORG
    );
}

#[test]
#[serial]
#[ignore = "requires network access to a remote Gitea server"]
fn user_remote_repos_lists_user_repos() {
    let client = OnlineClient::new();
    let records = client.get_json(&format!("/api/gitea/user-remote-repos/{}/{}", SERVER, USER));
    assert!(
        !records.as_array().expect("records as array").is_empty(),
        "no repos found for {}",
        USER
    );
}
