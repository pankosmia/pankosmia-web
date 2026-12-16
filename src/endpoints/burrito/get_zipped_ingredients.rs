use crate::structs::AppSettings;
use crate::structs::BytesOrError;
use crate::utils::json_responses::make_augmented_bad_json_data_response;
use crate::utils::i18n::do_i18n;
use crate::utils::paths::{check_path_components, check_dir_path_string_components, repo_ingredient_path, repo_full_path};
use rocket::http::{ContentType, Status};
use rocket::response::status;
use rocket::{get, State};
use std::path::{Components, PathBuf};
use crate::utils::response::not_ok_bad_repo_json_response;
use crate::utils::zip::{make_zip_file};

/// *`GET /ingredient/zipped/<repo_path>?ipath=my_burrito_path`*
///
/// Typically mounted as **`/api/burrito/ingredient/zipped/<repo_path>?ipath=my_burrito_path`**
///
/// Returns a zip of ingredients under the provided path. .bak files are not included.
#[get("/ingredient/zipped/<repo_path..>?<ipath>")]
pub async fn raw_zipped_ingredient(
    state: &State<AppSettings>,
    repo_path: PathBuf,
    ipath: String,
) -> status::Custom<(ContentType, BytesOrError)> {
    let path_components: Components<'_> = repo_path.components();
    if check_path_components(&mut path_components.clone())
        && check_dir_path_string_components(ipath.clone())
    {
        // Find directory
        let full_repo_path = repo_full_path(&state.repo_dir.lock().unwrap(), &repo_path);
        let path_to_serve = repo_ingredient_path(&full_repo_path, &ipath);
        if !std::path::Path::new(&path_to_serve).is_dir() {
            return status::Custom(
                Status::BadRequest,
                (
                    ContentType::JSON,
                    BytesOrError::Error(
                        make_augmented_bad_json_data_response(do_i18n(
                            state,
                            "burrito",
                            "repo_or_ingredient_dir_not_located",
                            vec![],
                        )),
                    ),
                ),
            );
        }
        let temp_zip_path = match make_zip_file(&path_to_serve, true) {
            Ok(t) => t,
            Err(e) => {
                return status::Custom(
                    Status::InternalServerError,
                    (
                        ContentType::JSON,
                        BytesOrError::Error(make_augmented_bad_json_data_response(do_i18n(
                            state,
                            "burrito",
                            "zip_read_error",
                            vec![e.to_string()],
                        ))),
                    ),
                )
            }
        };
        match std::fs::read(&temp_zip_path) {
            Ok(b) => status::Custom(
                Status::Ok,
                (
                    ContentType::ZIP,
                    BytesOrError::Bytes(b),
                ),
            ),
            Err(e) => status::Custom(
                Status::InternalServerError,
                (
                    ContentType::JSON,
                    BytesOrError::Error(make_augmented_bad_json_data_response(do_i18n(
                        state,
                        "burrito",
                        "zip_read_error",
                        vec![e.to_string()],
                    ))),
                ),
            )
        }
    } else {
        let status::Custom(status, (content_type, body)) =
            not_ok_bad_repo_json_response(state);
        status::Custom(status, (content_type, BytesOrError::Error(body)))
    }
}
