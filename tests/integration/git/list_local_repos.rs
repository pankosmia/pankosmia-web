use crate::common::{copy_repo, json_body, make_client, working_repo_path};
use rocket::http::{ContentType, Status};
use rocket::local::blocking::Client;
use serde_json::Value;
use serial_test::serial;
use std::collections::BTreeSet;

fn listed_repos(client: &Client) -> BTreeSet<String> {
    let response = client.get("/api/git/list-local-repos").dispatch();
    assert_eq!(response.status(), Status::Ok);
    assert_eq!(response.content_type(), Some(ContentType::JSON));
    json_body(response)
        .as_array()
        .expect("repos as array")
        .iter()
        .map(|r| r.as_str().expect("repo as string").to_string())
        .collect()
}

fn summaries(client: &Client) -> Value {
    let response = client.get("/api/burrito/metadata/summaries").dispatch();
    assert_eq!(response.status(), Status::Ok);
    json_body(response)
}

fn source_name(repo_name: &str) -> String {
    let metadata_string =
        std::fs::read_to_string(format!("./test_data/sources/repos/{}/metadata.json", repo_name))
            .expect("source metadata");
    let metadata: Value = serde_json::from_str(&metadata_string).expect("source metadata as json");
    metadata["identification"]["name"]["en"]
        .as_str()
        .expect("source name")
        .to_string()
}

#[test]
#[serial]
fn list_local_repos() {
    let client = make_client();
    assert!(listed_repos(&client).is_empty());

    copy_repo("fr_psle", "_local_/_local_");
    copy_repo("testVM1", "_local_/_local_");
    copy_repo("testVM2", "git.example.org/acme");
    let expected: BTreeSet<String> = [
        "_local_/_local_/fr_psle",
        "_local_/_local_/testVM1",
        "git.example.org/acme/testVM2",
    ]
    .iter()
    .map(|s| s.to_string())
    .collect();
    let repos = listed_repos(&client);
    assert_eq!(repos, expected);

    // Each listed repo has a summary whose name comes from the added repo's metadata
    let summaries = summaries(&client);
    let summaries_object = summaries.as_object().expect("summaries as object");
    assert_eq!(
        summaries_object.keys().cloned().collect::<BTreeSet<String>>(),
        repos
    );
    for repo in &repos {
        let repo_name = repo.rsplit('/').next().unwrap();
        assert_eq!(summaries_object[repo]["name"], source_name(repo_name).as_str());
    }

    // Special orgs, hidden entries and plain files are not listed
    copy_repo("fr_psle", "_local_/_archive_");
    copy_repo("fr_psle", "_local_/_quarantine_");
    copy_repo("fr_psle", "_local_/_updates_");
    copy_repo("fr_psle", "_local_/.hidden_org");
    copy_repo("fr_psle", ".hidden_server/acme");
    let org_path = working_repo_path("_local_/_local_");
    std::fs::create_dir(format!("{}/.hidden_repo", org_path)).expect("hidden repo dir");
    std::fs::write(format!("{}/stray.txt", org_path), "x").expect("stray file");
    assert_eq!(listed_repos(&client), expected);
}
