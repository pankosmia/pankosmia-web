use crate::structs::AppSettings;
use crate::utils::response::not_ok_augmented_i18n_json_response;
use rocket::http::{ContentType, Status};
use rocket::response::status;
use rocket::{get, State};

/// *`GET /log`*
///
/// Typically mounted as **`/api/system/log`**
///
/// Returns the raw log file if one is configured, otherwise 404.
#[get("/log")]
pub async fn raw_log(state: &State<AppSettings>) -> status::Custom<(ContentType, String)> {
    match state.log_path.clone() {
        Some(lp) => match std::fs::read_to_string(&lp) {
                Ok(lc) => return status::Custom(
                Status::Ok,
                (ContentType::new("application", "text/plain"), lc),
            ),
            Err(e) => not_ok_augmented_i18n_json_response(
                state,
                Status::InternalServerError,
                "system",
                "log_read_error",
                vec![lp.to_string(), e.to_string()],
            ),
            },
        None => not_ok_augmented_i18n_json_response(
            state,
            Status::NotFound,
            "system",
            "no_log_file",
            vec![],
        ),
    }
}
