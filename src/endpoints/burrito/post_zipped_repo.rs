use crate::structs::AppSettings;
use crate::utils::paths::{check_path_components, OS_SLASH};
use crate::utils::response::{
    not_ok_bad_repo_json_response, not_ok_i18n_json_response, ok_ok_json_response,
};
use crate::utils::zip::unpack_zip_file;
use rocket::form::{Form, FromForm};
use rocket::fs::TempFile;
use rocket::http::{ContentType, Status};
use rocket::response::status;
use rocket::{post, State};
use std::fs::File;
use std::path::{Components, Path, PathBuf};
use tempfile::NamedTempFile;
use zip::ZipArchive;

#[derive(FromForm)]
pub struct Upload<'f> {
    file: TempFile<'f>,
}

/// Returns a root depth if the zip looks a bit like a burrito, or an error if it cannot be read as a zip
fn check_burrito_zip(path: &NamedTempFile) -> Result<Option<usize>, String> {
    let zip_file = File::open(path).map_err(|e| e.to_string())?;
    let mut archive = ZipArchive::new(zip_file).map_err(|e| e.to_string())?;
    // Iterate over archive files, looking for metadata and ingredients
    let mut metadata_found: Option<String> = None;
    let mut ingredients_found: Option<String> = None;
    for i in 0..archive.len() {
        let file = archive.by_index(i).map_err(|e| e.to_string())?;
        let out_path = match file.enclosed_name() {
            Some(p) => p,
            None => continue,
        };
        let out_path_string = format!("{:?}", out_path);
        if file.is_file() {
            if out_path_string.ends_with("metadata.json\"") {
                metadata_found = Some(out_path_string.replace("metadata.json\"", "").replace("\"", ""));
            }
        } else if out_path_string.ends_with("ingredients/\"")
            || out_path_string.ends_with("ingredients\"")
        {
            ingredients_found = Some(out_path_string.replace("\"", ""));
        }
        if metadata_found.is_some() && ingredients_found.is_some() {
            break;
        }
    }
    let found = metadata_found.is_some() && ingredients_found.is_some() && ingredients_found.clone().unwrap().starts_with(metadata_found.clone().unwrap().as_str());
    if found {
        Ok(Some(metadata_found.unwrap().chars().filter(|c| *c == '/' || *c == '\\').count()))
    } else {
        Ok(None)
    }
}

/// *`POST /zipped/<repo_path>`*
///
/// Typically mounted as **`/api/burrito/zipped/<repo_path>`**
///
/// Writes a new repo from a zip. The path must start with _local_/_sideloaded_
#[post(
    "/zipped/<repo_path..>",
    format = "multipart/form-data",
    data = "<form>"
)]
pub async fn post_zipped_repo(
    state: &State<AppSettings>,
    repo_path: PathBuf,
    mut form: Form<Upload<'_>>,
) -> status::Custom<(ContentType, String)> {
    let path_components: Components<'_> = repo_path.components();
    let full_repo_path = format!(
        "{}{}{}",
        state.repo_dir.lock().unwrap(),
        OS_SLASH,
        &repo_path.display().to_string()
    );
    if check_path_components(&mut path_components.clone()) {
        let mut path_n = 0;
        for path_component in path_components {
            let path_string = path_component
                .clone()
                .as_os_str()
                .to_str()
                .unwrap()
                .to_string();
            if (path_n == 0) && (path_string != "_local_".to_string()) {
                return not_ok_i18n_json_response(
                    state,
                    Status::BadRequest,
                    "burrito",
                    "local_component_error",
                    vec![path_string.to_string()],
                );
            }
            if (path_n == 1) && (path_string != "_sideloaded_".to_string()) {
                return not_ok_i18n_json_response(
                    state,
                    Status::BadRequest,
                    "burrito",
                    "sideloaded_component_error",
                    vec![path_string.to_string()],
                );
            }
            path_n += 1;
        }
        if Path::new(&full_repo_path).exists() {
            return not_ok_i18n_json_response(
                state,
                Status::BadRequest,
                "burrito",
                "repo_already_exists",
                vec![],
            );
        }
        // Copy upload to temp file we manage
        let file_path = match NamedTempFile::new() {
            Ok(f) => f,
            Err(e) => {
                return not_ok_i18n_json_response(
                    state,
                    Status::InternalServerError,
                    "burrito",
                    "zip_write_error",
                    vec![e.to_string()],
                )
            }
        };
        if let Err(e) = form.file.move_copy_to(&file_path).await {
            return not_ok_i18n_json_response(
                state,
                Status::InternalServerError,
                "burrito",
                "zip_write_error",
                vec![e.to_string()],
            );
        }

        // Check burrito
        let burrito_zip_depth = match check_burrito_zip(&file_path) {
            Ok(Some(depth)) => Some(depth),
            Ok(None) => {
                return not_ok_i18n_json_response(
                    state,
                    Status::BadRequest,
                    "burrito",
                    "zip_not_burrito",
                    vec![],
                )
            }
            Err(e) => {
                return not_ok_i18n_json_response(
                    state,
                    Status::BadRequest,
                    "burrito",
                    "zip_read_error",
                    vec![e],
                )
            }
        };

        match std::fs::create_dir_all(&full_repo_path) {
            Ok(_) => (),
            Err(e) => {
                return not_ok_i18n_json_response(
                    state,
                    Status::InternalServerError,
                    "burrito",
                    "repo_dir_create_error",
                    vec![e.to_string()],
                )
            }
        }

        // Unpack zip
        match unpack_zip_file(file_path, full_repo_path, burrito_zip_depth, false).await {
            Ok(_) => ok_ok_json_response(state),
            Err(e) => not_ok_i18n_json_response(
                state,
                Status::InternalServerError,
                "burrito",
                "zip_write_error",
                vec![e.to_string()],
            ),
        }
    } else {
        not_ok_bad_repo_json_response(state)
    }
}
