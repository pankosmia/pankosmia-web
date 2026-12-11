use crate::structs::AppSettings;
use crate::utils::git::git_repo_path;
use crate::utils::paths::check_path_components;
use crate::utils::response::{
    not_ok_git_operation_error_json_response, not_ok_repo_dir_not_git_json_response, not_ok_repo_open_error_json_response,
    json_payload_response, not_ok_bad_repo_json_response, not_ok_i18n_json_response,
};
use git2::Repository;
use rocket::http::{ContentType, Status};
use rocket::response::status;
use rocket::{get, State};
use serde_json::{json, Value};
use std::path::{Components, PathBuf};

/// *`GET /branches/<repo_path>`*
///
/// Typically mounted as **`/api/git/branches/<repo_path>`**
///
/// List branches for the given repo path.
#[get("/branches/<repo_path..>")]
pub async fn list_branches_for_repo(
    state: &State<AppSettings>,
    repo_path: PathBuf,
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
                let branches = match repo.branches(None) {
                    Ok(v) => v,
                    Err(e) => {
                        return not_ok_i18n_json_response(
                            state,
                            Status::InternalServerError,
                            "git",
                            "branches_list_error",
                            vec![e.to_string()],
                        )
                    }
                };
                let head = match repo.head() {
                    Ok(h) => h,
                    Err(e) => {
                        return not_ok_git_operation_error_json_response(
                            state,
                            Status::InternalServerError,
                            vec![format!("Could not locate head: {}", e)],
                        )
                    }
                };
                let head_branch_name = match head.name() {
                    Ok(n) => n,
                    Err(e) => {
                        return not_ok_git_operation_error_json_response(
                            state,
                            Status::InternalServerError,
                            vec![format!("Could not get branch name from head: {}", e)],
                        )
                    }
                };
                let branch_vec: Vec<Value> = branches
                    .map(|b| -> Value {
                        match b {
                            Ok(v) => {
                                let bname = v.0.name().ok().flatten().unwrap_or("??");
                                let is_head =
                                    head_branch_name.ends_with(format!("/{}", bname).as_str());
                                json!({"name": bname, "is_head": is_head })
                            }
                            Err(_) => json!({"name": "???"}),
                        }
                    })
                    .collect();
                let return_json = json!({ "branches": branch_vec });
                json_payload_response(Status::Ok, return_json)
            }
            Err(e) => not_ok_repo_open_error_json_response(
                state,
                Status::InternalServerError,
                vec![e.to_string()],
            ),
        }
    } else {
        not_ok_bad_repo_json_response(state)
    }
}
