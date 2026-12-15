use crate::structs::AppSettings;
use crate::utils::git::git_repo_path;
use crate::utils::paths::check_path_components;
use crate::utils::response::{
    not_ok_bad_repo_json_response, not_ok_i18n_json_response,
    not_ok_repo_dir_not_git_json_response, not_ok_repo_open_error_json_response,
    ok_ok_json_response,
};
use git2::{BranchType, Repository};
use rocket::http::{ContentType, Status};
use rocket::response::status;
use rocket::{post, State};
use std::path::PathBuf;

/// *`POST /delete-branch/<branch_ref>/<repo_path>`*
///
/// Typically mounted as **`/api/git/delete-branch/<branch_ref>/<repo_path>`**
///
/// Deletes the named local branch of the given repo. The branch must exist and must not be the current branch.
#[post("/delete-branch/<branch_ref>/<repo_path..>")]
pub async fn delete_branch(
    state: &State<AppSettings>,
    repo_path: PathBuf,
    branch_ref: String,
) -> status::Custom<(ContentType, String)> {
    if !check_path_components(&mut repo_path.components()) {
        return not_ok_bad_repo_json_response(state);
    }
    let repo_dir_string = state.repo_dir.lock().unwrap().clone();
    let repo_url_string = repo_path.display().to_string();
    let repo_path_string = match git_repo_path(repo_dir_string, repo_url_string.clone()) {
        Some(s) => s,
        None => {
            return not_ok_repo_dir_not_git_json_response(
                state,
                Status::BadRequest,
                vec![repo_url_string],
            );
        }
    };
    let repo = match Repository::open(repo_path_string) {
        Ok(r) => r,
        Err(e) => {
            return not_ok_repo_open_error_json_response(
                state,
                Status::InternalServerError,
                vec![e.to_string()],
            );
        }
    };
    let mut branch = match repo.find_branch(&branch_ref, BranchType::Local) {
        Ok(b) => b,
        Err(e) => {
            return not_ok_i18n_json_response(
                state,
                Status::NotFound,
                "git",
                "branch_not_found",
                vec![branch_ref, e.to_string()],
            );
        }
    };
    if branch.is_head() {
        return not_ok_i18n_json_response(
            state,
            Status::Conflict,
            "git",
            "branch_is_current",
            vec![branch_ref],
        );
    }
    match branch.delete() {
        Ok(_) => ok_ok_json_response(state),
        Err(e) => not_ok_i18n_json_response(
            state,
            Status::InternalServerError,
            "git",
            "branch_delete_error",
            vec![branch_ref, e.to_string()],
        ),
    }
}
