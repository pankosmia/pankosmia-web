use crate::common::{copy_repo, json_body, make_client, working_repo_path};
use git2::{BranchType, Repository, StatusOptions};
use rocket::http::Status;
use rocket::local::blocking::Client;
use serial_test::serial;

const REPO: &str = "_local_/_local_/fr_psle";

fn post_branch_op(client: &Client, op: &str, branch: &str) -> Status {
    client
        .post(format!("/api/git/{}/{}/{}", op, branch, REPO))
        .dispatch()
        .status()
}

// (name, is_head) for local branches, sorted by name
fn listed_branches(client: &Client) -> Vec<(String, bool)> {
    let response = client.get(format!("/api/git/branches/{}", REPO)).dispatch();
    assert_eq!(response.status(), Status::Ok);
    let mut branches: Vec<(String, bool)> = json_body(response)["payload"]["branches"]
        .as_array()
        .expect("branches as array")
        .iter()
        .map(|b| {
            (
                b["name"].as_str().expect("branch name").to_string(),
                b["is_head"].as_bool().expect("is_head"),
            )
        })
        .collect();
    branches.sort();
    branches
}

fn open_repo() -> Repository {
    Repository::open(working_repo_path(REPO)).expect("open repo")
}

fn head_name(repo: &Repository) -> String {
    repo.head().unwrap().name().unwrap().to_string()
}

fn assert_clean(repo: &Repository) {
    let mut opts = StatusOptions::new();
    opts.include_untracked(true).recurse_untracked_dirs(true);
    assert_eq!(repo.statuses(Some(&mut opts)).expect("statuses").len(), 0);
}

#[test]
#[serial]
fn list_branches() {
    let client = make_client();
    copy_repo("fr_psle", "_local_/_local_");
    let branches = listed_branches(&client);
    assert_eq!(branches.len(), 1);
    assert!(branches[0].1);
}

#[test]
#[serial]
fn list_branches_head_flag_uses_exact_name() {
    let client = make_client();
    copy_repo("fr_psle", "_local_/_local_");
    let original_branch = listed_branches(&client)[0].0.clone();
    // Branch names containing "/" can't be made through the API, so use git2
    let new_branch = format!("feature/{}", original_branch);
    let repo = open_repo();
    let tip = repo.head().unwrap().peel_to_commit().unwrap();
    repo.branch(&new_branch, &tip, false).unwrap();
    repo.set_head(&format!("refs/heads/{}", new_branch)).unwrap();
    let branches = listed_branches(&client);
    assert!(branches.contains(&(new_branch, true)));
    assert!(branches.contains(&(original_branch, false)));
}

#[test]
#[serial]
fn create_set_and_delete_branch() {
    let client = make_client();
    copy_repo("fr_psle", "_local_/_local_");
    let original_branch = listed_branches(&client)[0].0.clone();
    let original_tip = open_repo().head().unwrap().peel_to_commit().unwrap().id();

    // Create and switch: new branch starts at the old tip and is now HEAD
    assert_eq!(post_branch_op(&client, "new-branch", "feature"), Status::Ok);
    let repo = open_repo();
    assert_eq!(head_name(&repo), "refs/heads/feature");
    let feature_tip = repo
        .find_branch("feature", BranchType::Local)
        .unwrap()
        .get()
        .peel_to_commit()
        .unwrap()
        .id();
    assert_eq!(feature_tip, original_tip);
    assert_clean(&repo);
    let branches = listed_branches(&client);
    assert_eq!(branches.len(), 2);
    assert!(branches.contains(&("feature".to_string(), true)));
    assert!(branches.contains(&(original_branch.clone(), false)));

    // Creating an existing branch fails and leaves HEAD alone
    assert_eq!(
        post_branch_op(&client, "new-branch", "feature"),
        Status::InternalServerError
    );
    assert_eq!(head_name(&open_repo()), "refs/heads/feature");

    // The current branch cannot be deleted
    assert_eq!(post_branch_op(&client, "delete-branch", "feature"), Status::Conflict);
    assert_eq!(listed_branches(&client).len(), 2);

    // Switch back
    assert_eq!(post_branch_op(&client, "branch", &original_branch), Status::Ok);
    let repo = open_repo();
    assert_eq!(head_name(&repo), format!("refs/heads/{}", original_branch));
    assert_clean(&repo);
    assert!(listed_branches(&client).contains(&(original_branch.clone(), true)));

    // Switching to a missing branch fails and leaves HEAD alone
    assert_eq!(
        post_branch_op(&client, "branch", "missing"),
        Status::InternalServerError
    );
    assert!(listed_branches(&client).contains(&(original_branch.clone(), true)));

    // Delete the other branch
    assert_eq!(post_branch_op(&client, "delete-branch", "feature"), Status::Ok);
    let repo = open_repo();
    assert!(repo.find_branch("feature", BranchType::Local).is_err());
    assert_eq!(repo.head().unwrap().peel_to_commit().unwrap().id(), original_tip);
    assert_clean(&repo);
    assert_eq!(listed_branches(&client), vec![(original_branch, true)]);

    // Deleting a missing branch fails
    assert_eq!(post_branch_op(&client, "delete-branch", "feature"), Status::NotFound);
}

#[test]
#[serial]
fn set_branch_refuses_dirty_repo() {
    let client = make_client();
    copy_repo("fr_psle", "_local_/_local_");
    let original_branch = listed_branches(&client)[0].0.clone();
    assert_eq!(post_branch_op(&client, "new-branch", "feature"), Status::Ok);
    std::fs::write(
        format!("{}/ingredients/untracked.txt", working_repo_path(REPO)),
        "x",
    )
    .expect("write untracked file");
    assert_eq!(post_branch_op(&client, "branch", &original_branch), Status::Conflict);
    assert_eq!(head_name(&open_repo()), "refs/heads/feature");
}
