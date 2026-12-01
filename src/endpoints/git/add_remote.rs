use crate::structs::AppSettings;
use crate::utils::git::git_repo_path;
use crate::utils::paths::{check_path_components, check_path_string_components, os_slash_str};
use crate::utils::response::{
    not_ok_augmented_repo_dir_not_git_json_response, not_ok_augmented_repo_open_error_json_response,
    not_ok_augmented_bad_repo_json_response, not_ok_augmented_i18n_json_response, ok_ok_augmented_json_response,
};
use git2::Repository;
use regex::Regex;
use rocket::http::{ContentType, Status};
use rocket::response::status;
use rocket::{post, State};
use std::env;
use std::path::{Components, PathBuf};

/// *`POST /remote/add/<repo_path>?remote_name=<remote_name>&remote_url=<remote_url>`*
///
/// Typically mounted as **`/api/git/remote/add/<repo_path>?remote_name=<remote_name>&remote_url=<remote_url>`**
///
/// Adds a remote to the given repo path. **Do not add .git at the end of the remote url!**
#[post("/remote/add/<repo_path..>?<remote_name>&<remote_url>")]
pub async fn add_remote_to_repo(
    state: &State<AppSettings>,
    repo_path: PathBuf,
    remote_name: String,
    mut remote_url: String,
) -> status::Custom<(ContentType, String)> {
    let path_components: Components<'_> = repo_path.components();
    if check_path_components(&mut path_components.clone()) {
        let mut repo_dir_string = state.repo_dir.lock().unwrap().clone();
        let repo_url_string = repo_path.display().to_string();
        let repo_path_string = match git_repo_path(repo_dir_string.clone(), repo_url_string.clone())
        {
            Some(s) => s,
            None => {
                return not_ok_augmented_repo_dir_not_git_json_response(
                    state,
                    Status::BadRequest,
                    vec![repo_url_string.to_string()],
                );
            }
        };
        let remote_name_re = Regex::new(r"[^A-Za-z0-9_-]").unwrap();
        if remote_name_re.is_match(&remote_name) {
            return not_ok_augmented_i18n_json_response(
                state,
                Status::BadRequest,
                "git",
                "invalid_remote_name",
                vec![],
            );
        }
        let remote_transport_regex = Regex::new(r"^(https?|ssh|file)://|git@").unwrap();
        if !remote_transport_regex.is_match(&remote_url) {
            // Should be a three-part repo path
            if !check_path_string_components(remote_url.clone()) {
                return not_ok_augmented_bad_repo_json_response(state);
            }
            if env::consts::OS == "windows" {
                repo_dir_string = format!("{}{}", "/", repo_dir_string);
            }

            let path = format!("{}{}{}", &repo_dir_string, os_slash_str(), &remote_url);

            remote_url = format!("file://{}", path.replace('\\', "/"));
        }
        match Repository::open(repo_path_string) {
            Ok(repo) => match repo.remote(&remote_name, &remote_url) {
                Ok(_) => ok_ok_augmented_json_response(state),
                Err(e) => not_ok_augmented_i18n_json_response(
                    state,
                    Status::BadRequest,
                    "git",
                    "remote_add_error",
                    vec![e.to_string()],
                ),
            },
            Err(e) => not_ok_augmented_repo_open_error_json_response(
                state,
                Status::InternalServerError,
                vec![e.to_string()],
            ),
        }
    } else {
        not_ok_augmented_bad_repo_json_response(state)
    }
}
