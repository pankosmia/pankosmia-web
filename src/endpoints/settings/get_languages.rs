use crate::structs::AppSettings;
use crate::utils::response::{not_ok_augmented_i18n_json_response, ok_json_response};
use rocket::http::{ContentType, Status};
use rocket::response::status;
use rocket::{get, State};

/// *`GET /languages`*
///
/// Typically mounted as **`/api/settings/languages`**
///
/// Returns an array containing the current selected UI languages.
///
/// `["en"]`
#[get("/languages")]
pub fn get_languages(state: &State<AppSettings>) -> status::Custom<(ContentType, String)> {
    let languages = state.languages.lock().unwrap().clone();
    match serde_json::to_string(&languages) {
        Ok(v) => ok_json_response(v),
        Err(e) => not_ok_augmented_i18n_json_response(
            state,
            Status::BadRequest,
            "settings",
            "language_settings_parse_error",
            vec![e.to_string()],
        ),
    }
}
