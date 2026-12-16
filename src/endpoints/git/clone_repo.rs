use crate::static_vars::NET_IS_ENABLED;
use crate::structs::AppSettings;
use crate::utils::git::set_local_user;
use crate::utils::paths::{check_path_components, OS_SLASH};
use crate::utils::response::{
    not_ok_bad_repo_json_response, not_ok_git_operation_error_json_response, not_ok_offline_json_response,
    not_ok_i18n_json_response, ok_ok_json_response,
};
use git2::{build::RepoBuilder, AutotagOption, FetchOptions, Repository};
use rocket::http::{ContentType, Status};
use rocket::response::status;
use rocket::{post, State};
use std::path::{Components, Path, PathBuf};
use std::sync::atomic::Ordering;

/// POST /clone-repo/<repo_path>?<branch>&<transport>
///
/// Typically mounted as /api/git/clone-repo/<repo_path>?<branch>&<transport>
///
/// Clones a repository locally from the given repo_path.
///
/// An optional branch query parameter can be provided to clone a specific branch.
/// The request will fail if the specified branch does not exist on the remote.
///
/// The optional transport query parameter selects the source: `https` (default) clones from
/// `https://<repo_path>` and `http` from `http://<repo_path>`; both require the net flag.
/// `file` clones from `file://<working_dir>/<repo_path>` and does not require the net flag.
/// The working dir is absolute, so on Linux the URL starts with `file:///`.
#[post("/clone-repo/<repo_path..>?<branch>&<transport>")]
pub async fn clone_repo(
    state: &State<AppSettings>,
    repo_path: PathBuf,
    branch: Option<String>,
    transport: Option<String>,
) -> status::Custom<(ContentType, String)> {
    let transport = transport.unwrap_or_else(|| "https".to_string());
    if !["https", "http", "file"].contains(&transport.as_str()) {
        return not_ok_i18n_json_response(
            state,
            Status::BadRequest,
            "git",
            "bad_transport",
            vec![transport],
        );
    }
    let use_file_transport = transport == "file";
    let mut path_components: Components<'_> = repo_path.components();
    if check_path_components(&mut path_components.clone()) {
        let mut next_component = || -> Option<String> {
            path_components
                .next()
                .and_then(|c| c.as_os_str().to_str())
                .map(|c| c.to_string())
        };
        let (source, org, mut repo) = match (next_component(), next_component(), next_component()) {
            (Some(source), Some(org), Some(repo)) => (source, org, repo),
            _ => return not_ok_bad_repo_json_response(state),
        };
        if repo.ends_with(".git") {
            let repo_vec = repo.split(".").collect::<Vec<&str>>();
            let short_repo = &repo_vec[0..repo_vec.len() - 1];
            let short_repo_string = short_repo.join("/");
            repo = short_repo_string.as_str().to_owned();
        }
        let url_base = if use_file_transport {
            match std::path::absolute(&state.working_dir) {
                Ok(p) => {
                    let dir = p.display().to_string().replace("\\", "/");
                    // Windows absolute paths (C:/...) have no leading slash of their own
                    let sep = if dir.starts_with('/') { "" } else { "/" };
                    format!("file://{}{}/", sep, dir)
                }
                Err(e) => {
                    return not_ok_git_operation_error_json_response(
                        state,
                        Status::InternalServerError,
                        vec![e.to_string()],
                    )
                }
            }
        } else {
            format!("{}://", transport)
        };
        if !use_file_transport && !NET_IS_ENABLED.load(Ordering::Relaxed) {
            return not_ok_offline_json_response(state);
        }
        let url = url_base + &repo_path.display().to_string().replace("\\", "/");
        let local_path_str = format!(
            "{}{}{}{}{}{}{}",
            state.repo_dir.lock().unwrap().clone(),
            OS_SLASH,
            source,
            OS_SLASH,
            org,
            OS_SLASH,
            repo.as_str(),
        );
        let local_path = Path::new(&local_path_str);

        if let Some(selected_branch) = &branch {
            let mut fetch_opts = FetchOptions::new();
            fetch_opts.download_tags(AutotagOption::All);
            fetch_opts.depth(1);
            let mut builder = RepoBuilder::new();
            builder.fetch_options(fetch_opts);
            builder.branch(selected_branch);

            match builder.clone(&url, local_path) {
                Ok(new_repo) => {
                    match set_local_user(&new_repo) {
                        Ok(_) => ok_ok_json_response(state),
                        Err(e) => not_ok_git_operation_error_json_response(
                            state,
                            Status::InternalServerError,
                            vec![e.to_string()],
                        ),
                    }
                }
                Err(e) => not_ok_i18n_json_response(
                    state,
                    Status::BadRequest,
                    "git",
                    "clone_branch_error",
                    vec![selected_branch.to_string(), e.to_string()],
                ),
            }
        } else {
            match Repository::clone(&url, local_path) {
                Ok(new_repo) => {
                    match set_local_user(&new_repo) {
                        Ok(_) => ok_ok_json_response(state),
                        Err(e) => not_ok_git_operation_error_json_response(
                            state,
                            Status::InternalServerError,
                            vec![e.to_string()],
                        ),
                    }
                }
                Err(e) => not_ok_i18n_json_response(
                    state,
                    Status::BadRequest,
                    "git",
                    "clone_error",
                    vec![e.to_string()],
                ),
            }
        }
    } else {
        not_ok_bad_repo_json_response(state)
    }
}
