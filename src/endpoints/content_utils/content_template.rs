use crate::structs::AppSettings;
use crate::utils::paths::os_slash_str;
use crate::utils::response::{not_ok_augmented_i18n_json_response, ok_json_response};
use rocket::http::{ContentType, Status};
use rocket::response::status;
use rocket::{get, State};

/// *`GET /template/<template_name>/<filename>`*
///
/// Typically mounted as **`/api/content-utils/template/<template_name>/<filename>`**
///
/// Returns a content template of a particular type as plain text. The filename includes the suffix.
#[get("/template/<template_name>/<filename>")]
pub async fn content_template(
    state: &State<AppSettings>,
    template_name: String,
    filename: String,
) -> status::Custom<(ContentType, String)> {
    let path_to_serve = format!(
        "{}{}{}{}{}{}{}{}{}",
        &state.app_resources_dir,
        os_slash_str(),
        "templates",
        os_slash_str(),
        "content_templates",
        os_slash_str(),
        template_name.clone(),
        os_slash_str(),
        filename.clone()
    );

    match std::fs::read_to_string(path_to_serve) {
        Ok(v) => ok_json_response(v),
        Err(e) => not_ok_augmented_i18n_json_response(
            state,
            Status::BadRequest,
            "content_utils",
            "template_file_read_error",
            vec![filename.to_string(), template_name.to_string(), e.to_string()],
        ),
    }
}
