use crate::structs::AppSettings;
use crate::utils::git::git_repo_path;
use crate::utils::json_responses::make_bad_json_data_response;
use crate::utils::paths::check_path_components;
use crate::utils::response::{
    not_ok_augmented_bad_repo_json_response, not_ok_json_response, ok_ok_augmented_json_response,
};
use git2::Repository;
use regex::Regex;
use rocket::http::{ContentType, Status};
use rocket::response::status;
use rocket::{post, State};
use std::path::{Components, PathBuf};

/// *`POST /remote/delete/<repo_path>?remote_name=<remote_name>`*
///
/// Typically mounted as **`/api/git/remote/delete/<repo_path>?remote_name=<remote_name>`**
///
/// Deletes a remote from the given repo path.
#[post("/remote/delete/<repo_path..>?<remote_name>")]
pub async fn delete_remote_from_repo(
    state: &State<AppSettings>,
    repo_path: PathBuf,
    remote_name: String,
) -> status::Custom<(ContentType, String)> {
    let path_components: Components<'_> = repo_path.components();
    if check_path_components(&mut path_components.clone()) {
        let repo_dir_string = state.repo_dir.lock().unwrap().clone();
        let repo_url_string = repo_path.display().to_string();
        let repo_path_string = match git_repo_path(repo_dir_string.clone(), repo_url_string.clone())
        {
            Some(s) => s,
            None => {
                return not_ok_json_response(
                    Status::BadRequest,
                    make_bad_json_data_response(format!(
                        "repo directory '{}' does not exist or does not contain a .git directory",
                        &repo_url_string
                    )),
                );
            }
        };
        let remote_name_re = Regex::new(r"[^A-Za-z0-9_-]").unwrap();
        if remote_name_re.is_match(&remote_name) {
            return not_ok_json_response(
                Status::BadRequest,
                make_bad_json_data_response("Remote name contains invalid characters".to_string()),
            );
        }
        match Repository::open(repo_path_string) {
            Ok(repo) => match repo.remote_delete(&remote_name) {
                Ok(_) => ok_ok_augmented_json_response(state),
                Err(e) => not_ok_json_response(
                    Status::InternalServerError,
                    make_bad_json_data_response(format!(
                        "Could not delete remote from repo: {}",
                        e
                    )),
                ),
            },
            Err(e) => not_ok_json_response(
                Status::InternalServerError,
                make_bad_json_data_response(format!("Could not open repo: {}", e)),
            ),
        }
    } else {
        not_ok_augmented_bad_repo_json_response(state)
    }
}
