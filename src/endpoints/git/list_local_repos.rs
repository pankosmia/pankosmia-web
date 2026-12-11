use crate::structs::AppSettings;
use crate::utils::response::{not_ok_directory_read_error_json_response, ok_json_response};
use rocket::http::{ContentType, Status};
use rocket::response::status;
use rocket::{get, State};

/// *`GET /list-local-repos`*
///
/// Typically mounted as **`/api/git/list-local-repos`**
///
/// Returns a JSON array of local repo paths.
///
/// `["git.door43.org/BurritoTruck/fr_psle"]`
fn is_hidden(name: &str) -> bool {
    name.starts_with(".")
}

fn list_repos(root_path: &str) -> std::io::Result<Vec<String>> {
    let mut repos: Vec<String> = Vec::new();
    for server_entry in std::fs::read_dir(root_path)? {
        let server_path = server_entry?.path();
        let server_leaf = match server_path.file_name() {
            Some(leaf) => leaf.to_string_lossy().to_string(),
            None => continue,
        };
        if is_hidden(&server_leaf) {
            println!("Skipping server . file or dir {}", &server_leaf);
            continue;
        }
        if !server_path.is_dir() {
            println!("Skipping server non-dir {}", &server_leaf);
            continue;
        }
        for org_entry in std::fs::read_dir(&server_path)? {
            let org_path = org_entry?.path();
            let org_leaf = match org_path.file_name() {
                Some(leaf) => leaf.to_string_lossy().to_string(),
                None => continue,
            };
            let server_org = format!("{}/{}", server_leaf, org_leaf);
            if is_hidden(&org_leaf) {
                println!("Skipping org . file or dir {}", &server_org);
                continue;
            }
            if !org_path.is_dir() {
                println!("Skipping org non-dir {}", &server_org);
                continue;
            }
            if server_org == "_local_/_quarantine_" {continue};
            if server_org == "_local_/_archive_" {continue};
            if server_org == "_local_/_updates_" {continue};
            for repo_entry in std::fs::read_dir(&org_path)? {
                let repo_path = repo_entry?.path();
                let repo_leaf = match repo_path.file_name() {
                    Some(leaf) => leaf.to_string_lossy().to_string(),
                    None => continue,
                };
                let repo_url_string = format!("{}/{}", server_org, repo_leaf);
                if is_hidden(&repo_leaf) {
                    println!("Skipping repo . file or dir {}", &repo_leaf);
                    continue;
                }
                if !repo_path.is_dir() {
                    println!("Skipping repo non-dir {}", &repo_url_string);
                    continue;
                }
                repos.push(repo_url_string);
            }
        }
    }
    Ok(repos)
}

/// *`GET /list-local-repos`*
///
/// Typically mounted as **`/api/git/list-local-repos`**
///
/// Returns a JSON array of local repo paths.
///
/// `["git.door43.org/BurritoTruck/fr_psle"]`
#[get("/list-local-repos")]
pub fn list_local_repos(state: &State<AppSettings>) -> status::Custom<(ContentType, String)> {
    let root_path = state.repo_dir.lock().unwrap().clone();
    let repos = match list_repos(&root_path) {
        Ok(r) => r,
        Err(e) => {
            return not_ok_directory_read_error_json_response(
                state,
                Status::InternalServerError,
                vec![e.to_string()],
            )
        }
    };
    match serde_json::to_string(&repos) {
        Ok(json_string) => ok_json_response(json_string),
        Err(e) => not_ok_directory_read_error_json_response(
            state,
            Status::InternalServerError,
            vec![e.to_string()],
        ),
    }
}
