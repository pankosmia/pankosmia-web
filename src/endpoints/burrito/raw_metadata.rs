use crate::structs::AppSettings;
use crate::utils::paths::{check_path_components, os_slash_str, repo_metadata_path};
use crate::utils::response::{not_ok_i18n_json_response, not_ok_bad_repo_json_response, ok_json_response};
use rocket::http::{ContentType, Status};
use rocket::response::status;
use rocket::{get, State};
use std::path::{Components, PathBuf};

/// *`GET /metadata/raw/<repo_path>`*
///
/// Typically mounted as **`/api/burrito/metadata/raw/<repo_path>`**
///
/// Returns the raw metadata.json file for the specified burrito, where *repo_path* is *`<server>/<org>/<repo>`* and refers to a local repo.
#[get("/metadata/raw/<repo_path..>")]
pub async fn raw_metadata(
    state: &State<AppSettings>,
    repo_path: PathBuf,
) -> status::Custom<(ContentType, String)> {
    let path_components: Components<'_> = repo_path.components();
    if check_path_components(&mut path_components.clone()) {
        let full_repo_path = state.repo_dir.lock().unwrap().clone()
            + os_slash_str()
            + &repo_path.display().to_string();
        let path_to_serve = repo_metadata_path(&full_repo_path);
        match std::fs::read_to_string(path_to_serve) {
            Ok(v) => ok_json_response(v),
            Err(e) => not_ok_i18n_json_response(
                state,
                Status::BadRequest,
                "burrito",
                "metadata_read_error",
                vec![e.to_string()],
            ),
        }
    } else {
        not_ok_bad_repo_json_response(state)
    }
}
