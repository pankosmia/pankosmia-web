use crate::structs::AppSettings;
use crate::utils::git::git_repo_path;
use crate::utils::paths::check_path_components;
use crate::utils::response::{
    not_ok_augmented_repo_dir_not_git_json_response, not_ok_augmented_repo_open_error_json_response,
    not_ok_augmented_bad_repo_json_response, not_ok_augmented_i18n_json_response, ok_ok_augmented_json_response,
};
use git2::{build::CheckoutBuilder, Repository, StatusOptions};
use rocket::http::{ContentType, Status};
use rocket::response::status;
use rocket::{post, State};
use std::path::PathBuf;

/// *`POST /branch/<branch_ref>/<repo_path>`*
///
/// Typically mounted as **`/api/git/branch/<branch_ref>/<repo_path>`**
///
/// Changes the selected branch for a given repo. The branch must exist.

#[post("/branch/<branch_ref>/<repo_path..>")]
pub async fn set_branch(
    state: &State<AppSettings>,
    repo_path: PathBuf,
    branch_ref: String,
) -> status::Custom<(ContentType, String)> {
    let path_components = repo_path.components();

    if !check_path_components(&mut path_components.clone()) {
        return not_ok_augmented_bad_repo_json_response(state);
    }

    let repo_dir_string = state.repo_dir.lock().unwrap().clone();
    let repo_url_string = repo_path.display().to_string();
    let repo_path_string = match git_repo_path(repo_dir_string.clone(), repo_url_string.clone()) {
        Some(s) => s,
        None => {
            return not_ok_augmented_repo_dir_not_git_json_response(
                state,
                Status::BadRequest,
                vec![repo_url_string.to_string()],
            );
        }
    };

    let repo = match Repository::open(&repo_path_string) {
        Ok(r) => r,
        Err(e) => {
            return not_ok_augmented_repo_open_error_json_response(
                state,
                Status::InternalServerError,
                vec![e.to_string()],
            );
        }
    };

    // Prevent checkout if repo is dirty
    let mut status_opts = StatusOptions::new();
    status_opts
        .include_untracked(true)
        .recurse_untracked_dirs(true);

    let statuses = match repo.statuses(Some(&mut status_opts)) {
        Ok(s) => s,
        Err(e) => {
            return not_ok_augmented_i18n_json_response(
                state,
                Status::InternalServerError,
                "git",
                "status_error",
                vec![e.to_string()],
            );
        }
    };

    let has_changes = statuses.iter().any(|entry| {
        let s = entry.status();
        s.is_wt_modified()
            || s.is_wt_new()
            || s.is_wt_deleted()
            || s.is_index_modified()
            || s.is_index_new()
            || s.is_index_deleted()
    });

    if has_changes {
        return not_ok_augmented_i18n_json_response(
            state,
            Status::Conflict,
            "git",
            "uncommitted_changes",
            vec![],
        );
    }

    // Full ref name (local branch)
    let branch_full = format!("refs/heads/{}", branch_ref);

    // Resolve branch
    let obj = match repo.revparse_single(&branch_full) {
        Ok(o) => o,
        Err(e) => {
            return not_ok_augmented_i18n_json_response(
                state,
                Status::InternalServerError,
                "git",
                "branch_resolve_error",
                vec![e.to_string()],
            );
        }
    };

    // Safe checkout (no force)
    if let Err(e) = repo.checkout_tree(&obj, Some(CheckoutBuilder::new().safe())) {
        return not_ok_augmented_i18n_json_response(
            state,
            Status::InternalServerError,
            "git",
            "checkout_error",
            vec![e.to_string()],
        );
    }

    // Move HEAD
    if let Err(e) = repo.set_head(&branch_full) {
        return not_ok_augmented_i18n_json_response(
            state,
            Status::InternalServerError,
            "git",
            "head_set_error",
            vec![e.to_string()],
        );
    }

    ok_ok_augmented_json_response(state)
}
