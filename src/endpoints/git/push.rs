use crate::static_vars::NET_IS_ENABLED;
use crate::structs::AppSettings;
use crate::utils::git::{git_repo_path, remote_needs_net};
use crate::utils::paths::home_dir_string;
use crate::utils::paths::{check_path_components, OS_SLASH};
use crate::utils::response::{
    not_ok_repo_dir_not_git_json_response, not_ok_repo_open_error_json_response,
    not_ok_bad_repo_json_response, not_ok_offline_json_response,
    not_ok_git_operation_error_json_response, not_ok_i18n_json_response, ok_ok_json_response,
};
use git2::{Cred, RemoteCallbacks, Repository, StatusOptions};
use rocket::http::{ContentType, Status};
use rocket::response::status;
use rocket::serde::json::Json;
use rocket::serde::Deserialize;
use rocket::{post, State};
use std::path::{Components, PathBuf};
use std::sync::atomic::Ordering;

#[derive(Deserialize, Clone)]
pub struct PushForm {
    remote: String,
    cred_type: String,
    username: Option<String>,
    pass_key: Option<String>,
}
/// *`POST /push/<remote>/<repo_path>`*
///
/// Typically mounted as **`/api/git/push/<remote>/<repo_path>`**
///
/// Push to remote from the given repo path. In the JSON body,
/// - cred_type is the type of SSH key, eg 'rsa', or 'https'
/// - pass_key is the optional passkey for the SSH key or the required password for plaintext
/// - username is required for HTTPS only
///
/// The net flag is required only if the remote url is a network transport (http, https, ssh).
///
/// Fails with 409 if the repo has uncommitted changes, or if the remote has changes that must be pulled first.
#[post("/push/<repo_path..>", format = "json", data = "<json_form>")]
pub async fn push_repo(
    state: &State<AppSettings>,
    repo_path: PathBuf,
    json_form: Json<PushForm>,
) -> status::Custom<(ContentType, String)> {
    let git_ssh_credentials_callback = |_user: &str,
                                        _user_from_url: Option<&str>,
                                        _cred: git2::CredentialType|
     -> Result<Cred, git2::Error> {
        let system_user = "git".to_string();
        let user = _user_from_url.unwrap_or(system_user.as_str());
        let cred = match Cred::ssh_key(
            user,
            Some(std::path::Path::new(&format!(
                "{}{}.ssh{}id_{}.pub",
                home_dir_string(),
                OS_SLASH,
                OS_SLASH,
                &json_form.cred_type
            ))),
            std::path::Path::new(&format!(
                "{}{}.ssh{}id_{}",
                home_dir_string(),
                OS_SLASH,
                OS_SLASH,
                &json_form.cred_type
            )),
            match &json_form.pass_key {
                Some(s) => Some(s.as_str()),
                None => None,
            },
        ) {
            Ok(c) => {
                // println!("Cred created successfully!");
                Ok(c)
            }
            Err(e) => {
                println!("Could not create cred: {}", e);
                Err(e)
            }
        };
        cred
    };

    let git_https_credentials_callback = |_: &str, _: Option<&str>, _: git2::CredentialType| {
        match (&json_form.username, &json_form.pass_key) {
            (Some(username), Some(pass_key)) => {
                Cred::userpass_plaintext(username.as_str(), pass_key.as_str())
            }
            (None, _) => Err(git2::Error::from_str("No username")),
            (_, None) => Err(git2::Error::from_str("No password key")),
        }
    };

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
                // Refuse to push from a dirty repo
                let mut status_opts = StatusOptions::new();
                status_opts
                    .include_untracked(true)
                    .recurse_untracked_dirs(true);
                let is_dirty = match repo.statuses(Some(&mut status_opts)) {
                    Ok(statuses) => !statuses.is_empty(),
                    Err(e) => {
                        return not_ok_i18n_json_response(
                            state,
                            Status::InternalServerError,
                            "git",
                            "status_error",
                            vec![e.to_string()],
                        )
                    }
                };
                if is_dirty {
                    return not_ok_i18n_json_response(
                        state,
                        Status::Conflict,
                        "git",
                        "push_uncommitted_changes",
                        vec![],
                    );
                }
                let mut remote_object = match repo.find_remote(&json_form.remote.as_str()) {
                    Ok(ro) => ro,
                    Err(e) => {
                        return not_ok_i18n_json_response(
                            state,
                            Status::BadRequest,
                            "git",
                            "remote_not_found",
                            vec![json_form.remote.to_string(), e.to_string()],
                        )
                    }
                };
                if remote_needs_net(remote_object.url().unwrap_or("")) && !NET_IS_ENABLED.load(Ordering::Relaxed) {
                    return not_ok_offline_json_response(state);
                }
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
                let mut remote_callbacks = RemoteCallbacks::new();
                remote_callbacks.credentials(git_ssh_credentials_callback);
                let mut push_options = git2::PushOptions::new();
                if json_form.cred_type == "https" {
                    remote_callbacks.credentials(git_https_credentials_callback);
                } else {
                    remote_callbacks.credentials(git_ssh_credentials_callback);
                }
                push_options.remote_callbacks(remote_callbacks);
                match remote_object.push::<&str>(&[head_branch_name], Some(&mut push_options)) {
                    Ok(_) => ok_ok_json_response(state),
                    Err(e) if e.code() == git2::ErrorCode::NotFastForward => {
                        not_ok_i18n_json_response(
                            state,
                            Status::Conflict,
                            "git",
                            "push_not_fast_forward",
                            vec![],
                        )
                    }
                    Err(e) => not_ok_i18n_json_response(
                        state,
                        Status::InternalServerError,
                        "git",
                        "push_error",
                        vec![e.to_string()],
                    ),
                }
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
