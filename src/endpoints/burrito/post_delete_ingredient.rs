use crate::structs::AppSettings;
use crate::utils::paths::{check_path_components, check_path_string_components, os_slash_str};
use crate::utils::response::{
    not_ok_augmented_bad_repo_json_response, not_ok_augmented_i18n_json_response, ok_ok_augmented_json_response,
};
use rocket::http::{ContentType, Status};
use rocket::response::status;
use rocket::{post, State};
use std::path::{Components, PathBuf};

/// *`POST /ingredient/delete/<repo_path>?ipath=my_burrito_path`*
///
/// Typically mounted as **`/api/burrito/ingredient/delete/<repo_path>?ipath=my_burrito_path`**
///
/// Deletes a file from a repo.
#[post("/ingredient/delete/<repo_path..>?<ipath>")]
pub async fn post_delete_ingredient(
    state: &State<AppSettings>,
    repo_path: PathBuf,
    ipath: String,
) -> status::Custom<(ContentType, String)> {
    let path_components: Components<'_> = repo_path.components();
    let repo_dir = state.repo_dir.lock().expect("lock for repo dir");
    let full_repo_path =
        repo_dir.clone() + os_slash_str() + &repo_path.display().to_string();
    if check_path_components(&mut path_components.clone())
        && check_path_string_components(ipath.clone())
        && std::fs::metadata(&full_repo_path).is_ok()
    {
        let destination = full_repo_path + "/ingredients/" + ipath.clone().as_str();
        if !std::path::Path::new(&destination).exists() {
            return not_ok_augmented_i18n_json_response(
                state,
                Status::BadRequest,
                "burrito",
                "no_such_file",
                vec![destination.to_string()],
            );
        }
        let destination_backup_path = format!("{}.bak", &destination);
        match std::fs::rename(&destination, &destination_backup_path) {
            Ok(_) => ok_ok_augmented_json_response(state),
            Err(e) => {
                not_ok_augmented_i18n_json_response(
                    state,
                    Status::InternalServerError,
                    "burrito",
                    "file_delete_error",
                    vec![e.to_string()],
                )
            }
        }
    } else {
        not_ok_augmented_bad_repo_json_response(state)
    }
}
