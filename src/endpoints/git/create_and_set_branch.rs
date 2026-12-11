use crate::structs::AppSettings;
use crate::utils::git::git_repo_path;
use crate::utils::paths::check_path_components;
use crate::utils::response::{
    not_ok_git_operation_error_json_response, not_ok_repo_dir_not_git_json_response,
    not_ok_bad_repo_json_response, not_ok_i18n_json_response, ok_ok_json_response,
};
use git2::{BranchType, Repository};
use rocket::http::{ContentType, Status};
use rocket::response::status;
use rocket::{post, State};
use std::path::{Components, PathBuf};

/// *`POST /new-branch/<branch_ref>/<repo_path>`*
///
/// Typically mounted as **`/api/git/new-branch/<branch_ref>/<repo_path>`**
///
/// Creates and changes to the named branch for a given repo. The branch must not exist.

#[post("/new-branch/<branch_ref>/<repo_path..>")]
pub async fn create_and_set_branch(
    state: &State<AppSettings>,
    repo_path: PathBuf,
    branch_ref: String,
) -> status::Custom<(ContentType, String)> {
    let path_components: Components<'_> = repo_path.components();
    if check_path_components(&mut path_components.clone()) {
        let repo_dir_string = state.repo_dir.lock().unwrap().clone();
        let repo_url_string = repo_path.display().to_string();
        let repo_path_string = match git_repo_path(repo_dir_string.clone(), repo_url_string.clone())
        {
            Some(s) => s,
            None => {
                return not_ok_repo_dir_not_git_json_response(
                    state,
                    Status::BadRequest,
                    vec![repo_url_string.to_string()],
                );
            }
        };
        match Repository::open(repo_path_string) {
            Ok(repo) => {
                // Check branch does not exist
                let branch_full_name = format!("refs/heads/{}", branch_ref);
                match repo.find_branch(&branch_ref, BranchType::Local) {
                    Ok(_) => {
                        return not_ok_i18n_json_response(
                            state,
                            Status::InternalServerError,
                            "git",
                            "branch_exists",
                            vec![branch_ref.to_string()],
                        )
                    }
                    Err(_) => (),
                }
                // Get last commit of current head
                let head_commit = match repo.head().and_then(|h| h.peel_to_commit()) {
                    Ok(c) => c,
                    Err(e) => {
                        return not_ok_git_operation_error_json_response(
                            state,
                            Status::InternalServerError,
                            vec![format!("Could not get head commit: {}", e)],
                        )
                    }
                };
                // Make new branch
                match repo.branch(&branch_ref, &head_commit, false) {
                    Ok(_) => (),
                    Err(e) => {
                        return not_ok_i18n_json_response(
                            state,
                            Status::InternalServerError,
                            "git",
                            "branch_create_error",
                            vec![branch_ref.to_string(), e.to_string()],
                        )
                    }
                }
                // Set head
                match repo.set_head(&branch_full_name) {
                    Ok(_) => ok_ok_json_response(state),
                    Err(e) => not_ok_i18n_json_response(
                        state,
                        Status::InternalServerError,
                        "git",
                        "head_set_error",
                        vec![e.to_string()],
                    ),
                }
            }
            Err(e) => not_ok_i18n_json_response(
                state,
                Status::InternalServerError,
                "git",
                "repo_open_error",
                vec![e.to_string()],
            ),
        }
    } else {
        not_ok_bad_repo_json_response(state)
    }
}
