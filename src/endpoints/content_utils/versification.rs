use crate::structs::AppSettings;
use crate::utils::paths::{versification_template_path};
use crate::utils::response::{not_ok_i18n_json_response, ok_json_response};
use rocket::http::{ContentType, Status};
use rocket::response::status;
use rocket::{get, State};

/// *`GET /versification/<versification_name>`*
///
/// Typically mounted as **`/api/content-utils/versification/<versification_name>`**
///
/// Returns chapter/verse info for a given versification as JSON
#[get("/versification/<versification_name>")]
pub async fn versification(
    state: &State<AppSettings>,
    versification_name: String,
) -> status::Custom<(ContentType, String)> {
    let path_to_serve = versification_template_path(&state.app_resources_dir, &versification_name);

    match std::fs::read_to_string(path_to_serve) {
        Ok(v) => ok_json_response(v),
        Err(e) => not_ok_i18n_json_response(
            state,
            Status::BadRequest,
            "content_utils",
            "versification_read_error",
            vec![versification_name.to_string(), e.to_string()],
        ),
    }
}
