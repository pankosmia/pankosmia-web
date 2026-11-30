use crate::structs::AppSettings;
use crate::utils::json_responses::{make_augmented_bad_json_data_response, make_augmented_good_json_data_response, make_bad_json_data_response, make_good_json_data_response};
use rocket::http::{ContentType, Status};
use rocket::response::status;
use serde_json::{json, Value};
use crate::utils::i18n::do_i18n;
use rocket::State;

pub(crate) fn string_response(
    status_code: Status,
    mime_type: ContentType,
    content: String,
) -> status::Custom<(ContentType, String)> {
    status::Custom(status_code, (mime_type, content))
}

pub(crate) fn json_payload_response(
    status_code: Status,
    content: Value,
) -> status::Custom<(ContentType, String)> {
    let ok_content = json!({"is_good": status_code == Status::Ok, "payload": content});
    status::Custom(
        status_code,
        (
            ContentType::JSON,
            serde_json::to_string(&ok_content).unwrap(),
        ),
    )
}

pub(crate) fn ok_json_response(content: String) -> status::Custom<(ContentType, String)> {
    string_response(Status::Ok, ContentType::JSON, content)
}

pub(crate) fn ok_ok_json_response() -> status::Custom<(ContentType, String)> {
    ok_json_response(make_good_json_data_response("ok".to_string()))
}

pub(crate) fn ok_ok_augmented_json_response(
    state: &State<AppSettings>,
) -> status::Custom<(ContentType, String)> {
    ok_json_response(make_augmented_good_json_data_response(do_i18n(
        state,
        "general",
        "ok",
        vec![],
    )))
}

pub(crate) fn not_ok_json_response(
    status_code: Status,
    content: String,
) -> status::Custom<(ContentType, String)> {
    string_response(status_code, ContentType::JSON, content)
}

pub(crate) fn not_ok_augmented_bad_repo_json_response(state: &State<AppSettings>) -> status::Custom<(ContentType, String)> {
    not_ok_json_response(
        Status::BadRequest,
        make_augmented_bad_json_data_response(do_i18n(
        state,
        "general",
        "bad_repo_or_ingredient_path",
        vec![],
    )),
    )
}

pub(crate) fn not_ok_bad_repo_json_response() -> status::Custom<(ContentType, String)> {
    not_ok_json_response(
        Status::BadRequest,
        make_bad_json_data_response("bad repo path or ingredient path".to_string()),
    )
}

pub(crate) fn not_ok_augmented_offline_json_response(state: &State<AppSettings>) -> status::Custom<(ContentType, String)> {
    not_ok_json_response(
        Status::BadRequest,
        make_augmented_bad_json_data_response(do_i18n(
        state,
        "general",
        "offline_mode",
        vec![],
    )),
    )
}

pub(crate) fn not_ok_offline_json_response() -> status::Custom<(ContentType, String)> {
    not_ok_json_response(
        Status::Unauthorized,
        make_bad_json_data_response("offline mode".to_string()),
    )
}
