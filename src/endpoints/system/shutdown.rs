use rocket::{Shutdown, State, post};
use rocket::response::status;
use rocket::http::ContentType;
use crate::structs::AppSettings;
use crate::utils::response::ok_ok_augmented_json_response;

/// *`POST /shutdown`*
///
/// Typically mounted as **`/api/system/shutdown`**
///
/// Performs a graceful shutdown of the server.

#[post("/shutdown")]
pub fn shutdown(
    state: &State<AppSettings>,
    shutdown: Shutdown,
) -> status::Custom<(ContentType, String)> {
    shutdown.notify();
    ok_ok_augmented_json_response(state)
}