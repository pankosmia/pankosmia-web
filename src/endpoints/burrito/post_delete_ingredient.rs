use crate::structs::AppSettings;
use crate::utils::paths::{
    check_path_components, check_path_string_components, repo_full_path, repo_ingredient_path,
};
use crate::utils::response::{
    not_ok_bad_repo_json_response, not_ok_i18n_json_response, ok_ok_json_response,
};
use rocket::http::{ContentType, Status};
use rocket::response::status;
use rocket::{State, post};
use std::path::{Components, PathBuf};

/// *`POST /ingredient/delete/<repo_path>?ipath=my_burrito_path&no_bak`*
///
/// Typically mounted as **`/api/burrito/ingredient/delete/<repo_path>?ipath=my_burrito_path&no_bak`**
///
/// Deletes a file from a repo. Makes a .bak file unless the no_bak option is specified
#[post("/ingredient/delete/<repo_path..>?<ipath>&<no_bak>")]
pub async fn post_delete_ingredient(
    state: &State<AppSettings>,
    repo_path: PathBuf,
    ipath: String,
    no_bak: Option<String>,
) -> status::Custom<(ContentType, String)> {
    let path_components: Components<'_> = repo_path.components();
    let repo_dir = state.repo_dir.lock().expect("lock for repo dir");
    let full_repo_path = repo_full_path(&repo_dir, &repo_path);
    if check_path_components(&mut path_components.clone())
        && check_path_string_components(ipath.clone())
        && std::fs::metadata(&full_repo_path).is_ok()
    {
        let destination = repo_ingredient_path(&full_repo_path, &ipath);
        if !std::path::Path::new(&destination).exists() {
            return not_ok_i18n_json_response(
                state,
                Status::BadRequest,
                "burrito",
                "no_such_file",
                vec![destination.to_string()],
            );
        }
        if no_bak.is_none() {
            let destination_backup_path = format!("{}.bak", &destination);
            match std::fs::rename(&destination, &destination_backup_path) {
                Ok(_) => ok_ok_json_response(state),
                Err(e) => not_ok_i18n_json_response(
                    state,
                    Status::InternalServerError,
                    "burrito",
                    "file_delete_error",
                    vec![e.to_string()],
                ),
            }
        } else {
            match std::fs::remove_file(&destination) {
                Ok(_) => ok_ok_json_response(state),
                Err(e) => not_ok_i18n_json_response(
                    state,
                    Status::InternalServerError,
                    "burrito",
                    "file_delete_error",
                    vec![e.to_string()],
                ),
            }
        }
    } else {
        not_ok_bad_repo_json_response(state)
    }
}
