use crate::structs::AppSettings;
use crate::utils::json_responses::make_bad_json_data_response;
use crate::utils::response::{not_ok_augmented_i18n_json_response, not_ok_json_response};
use rocket::http::{ContentType, Status};
use rocket::outcome::Outcome;
use rocket::response::status;
use rocket::{catch, Request, State};

#[catch(404)]
pub(crate) async fn not_found_catcher(req: &Request<'_>) -> status::Custom<(ContentType, String)> {
    match req.guard::<&State<AppSettings>>().await {
        Outcome::Success(state) => not_ok_augmented_i18n_json_response(
            state,
            Status::NotFound,
            "general",
            "resource_not_found",
            vec![req.uri().to_string()],
        ),
        _ => not_ok_json_response(
            Status::NotFound,
            make_bad_json_data_response(format!("Resource at URL {} was not found", req.uri())),
        ),
    }
}

#[catch(default)]
pub(crate) async fn default_catcher(req: &Request<'_>) -> status::Custom<(ContentType, String)> {
    match req.guard::<&State<AppSettings>>().await {
        Outcome::Success(state) => not_ok_augmented_i18n_json_response(
            state,
            Status::InternalServerError,
            "general",
            "unknown_serving_error",
            vec![req.uri().to_string()],
        ),
        _ => not_ok_json_response(
            Status::InternalServerError,
            make_bad_json_data_response(format!("Unknown error while serving {}", req.uri())),
        ),
    }
}
