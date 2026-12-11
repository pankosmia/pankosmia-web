use crate::structs::{AppSettings, BurritoMetadata};
use crate::utils::files::load_struct;
use crate::utils::burrito_metadata_edit::{
    remake_burrito_metadata_ingredients, stamp_burrito_metadata,
};
use crate::utils::git::add_and_commit_repo;
use crate::utils::paths::{check_path_components, repo_metadata_path};
use crate::utils::response::{
    not_ok_burrito_metadata_shape_error_json_response, not_ok_ingredients_metadata_error_json_response,
    not_ok_metadata_load_error_json_response,
    not_ok_metadata_parse_error_json_response,
    not_ok_metadata_to_json_error_json_response,
    not_ok_repo_dir_not_git_json_response, not_ok_repo_open_error_json_response,    not_ok_bad_repo_json_response, not_ok_i18n_json_response, ok_ok_json_response,
};
use git2::Repository;
use rocket::http::{ContentType, Status};
use rocket::response::status;
use rocket::serde::json::Json;
use rocket::serde::Deserialize;
use rocket::{post, State};
use std::path::{Components, PathBuf};
use crate::utils::git::git_repo_path;

/// *`POST /add-and-commit/<repo_path>`*
///
/// Typically mounted as **`/api/git/add-and-commit/<repo_path>`**
///
/// Adds and commits modified files for a given repo.

#[derive(Deserialize)]
pub struct AddCommitForm {
    commit_message: String,
}

#[post("/add-and-commit/<repo_path..>", format = "json", data = "<json_form>")]
pub async fn add_and_commit(
    state: &State<AppSettings>,
    repo_path: PathBuf,
    json_form: Json<AddCommitForm>,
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
        // Read repo metadata
        let path_to_repo_metadata = repo_metadata_path(&repo_path_string);
        let mut metadata_struct: BurritoMetadata = match load_struct(&path_to_repo_metadata) {
            Ok(v) => v,
            Err(e) if e.kind() == std::io::ErrorKind::InvalidData => {
                return not_ok_metadata_parse_error_json_response(
                    state,
                    Status::InternalServerError,
                    vec![e.to_string()],
                );
            }
            Err(e) => {
                return not_ok_metadata_load_error_json_response(
                    state,
                    Status::InternalServerError,
                    vec![e.to_string()],
                )
            }
        };
        // Update timestamps & revision
        if let Err(e) = stamp_burrito_metadata(&mut metadata_struct) {
            return not_ok_burrito_metadata_shape_error_json_response(
                state,
                Status::BadRequest,
                vec![e.to_string()],
            );
        }
        // Remake ingredients metadata
        if let Err(e) = remake_burrito_metadata_ingredients(
            &mut metadata_struct,
            &state.app_resources_dir,
            &repo_path_string,
        ) {
            return not_ok_ingredients_metadata_error_json_response(
                state,
                Status::InternalServerError,
                vec![e.to_string()],
            );
        }
        // Write metadata
        let new_metadata_string = match serde_json::to_string(&metadata_struct) {
            Ok(s) => s,
            Err(e) => {
                return not_ok_metadata_to_json_error_json_response(
                    state,
                    Status::InternalServerError,
                    vec![e.to_string()],
                )
            }
        };
        match std::fs::write(path_to_repo_metadata, new_metadata_string) {
            Ok(_) => (),
            Err(e) => {
                return not_ok_i18n_json_response(
                    state,
                    Status::InternalServerError,
                    "git",
                    "updated_metadata_write_error",
                    vec![e.to_string()],
                )
            }
        };
        // Git - open, add and commit repo
        let result = match Repository::open(repo_path_string) {
            Ok(repo) => match add_and_commit_repo(repo, &json_form.commit_message) {
                Ok(_) => ok_ok_json_response(state),
                Err(e) => {
                    return not_ok_i18n_json_response(
                        state,
                        Status::InternalServerError,
                        "git",
                        "commit_error",
                        vec![e.to_string()],
                    )
                }
            },
            Err(e) => not_ok_repo_open_error_json_response(
                state,
                Status::InternalServerError,
                vec![e.to_string()],
            ),
        };
        result
    } else {
        not_ok_bad_repo_json_response(state)
    }
}
