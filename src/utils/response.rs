use crate::structs::AppSettings;
use crate::utils::json_responses::{make_augmented_bad_json_data_response, make_augmented_good_json_data_response};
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

pub(crate) fn ok_ok_json_response(
    state: &State<AppSettings>,
) -> status::Custom<(ContentType, String)> {
    ok_json_response(make_augmented_good_json_data_response(do_i18n(
        state,
        "general",
        "ok",
        vec![],
    )))
}

pub(crate) fn ok_i18n_json_response(
    state: &State<AppSettings>,
    category: &str,
    key: &str,
    values: Vec<String>,
) -> status::Custom<(ContentType, String)> {
    ok_json_response(make_augmented_good_json_data_response(do_i18n(
        state, category, key, values,
    )))
}

pub(crate) fn not_ok_json_response(
    status_code: Status,
    content: String,
) -> status::Custom<(ContentType, String)> {
    string_response(status_code, ContentType::JSON, content)
}

pub(crate) fn not_ok_i18n_json_response(
    state: &State<AppSettings>,
    status_code: Status,
    category: &str,
    key: &str,
    values: Vec<String>,
) -> status::Custom<(ContentType, String)> {
    not_ok_json_response(
        status_code,
        make_augmented_bad_json_data_response(do_i18n(state, category, key, values)),
    )
}

// Helper taking (state, status_code, values) for messages with placeholders
macro_rules! i18n_helper {
    ($name:ident, $category:literal, $key:literal) => {
        pub(crate) fn $name(
            state: &State<AppSettings>,
            status_code: Status,
            values: Vec<String>,
        ) -> status::Custom<(ContentType, String)> {
            not_ok_i18n_json_response(state, status_code, $category, $key, values)
        }
    };
}

// Simple helper taking only state, for messages with no placeholders; the status is set by the macro call
macro_rules! simple_i18n_helper {
    ($name:ident, $status:expr, $category:literal, $key:literal) => {
        pub(crate) fn $name(state: &State<AppSettings>) -> status::Custom<(ContentType, String)> {
            not_ok_i18n_json_response(state, $status, $category, $key, vec![])
        }
    };
}

simple_i18n_helper!(not_ok_bad_repo_json_response, Status::BadRequest, "general", "bad_repo_or_ingredient_path");
simple_i18n_helper!(not_ok_offline_json_response, Status::BadRequest, "general", "offline_mode");
simple_i18n_helper!(not_ok_gitea_remote_not_ok_json_response, Status::BadGateway, "gitea", "remote_not_ok");
simple_i18n_helper!(not_ok_ffmpeg_not_found_json_response, Status::InternalServerError, "audio", "ffmpeg_not_found");


i18n_helper!(not_ok_user_settings_write_error_json_response, "settings", "user_settings_write_error");
i18n_helper!(not_ok_repo_dir_not_git_json_response, "git", "repo_dir_not_git");
i18n_helper!(not_ok_repo_open_error_json_response, "git", "repo_open_error");
i18n_helper!(not_ok_git_operation_error_json_response, "git", "git_operation_error");
i18n_helper!(not_ok_missing_field_json_response, "general", "missing_field");
i18n_helper!(not_ok_ingredients_metadata_error_json_response, "burrito", "ingredients_metadata_error");
i18n_helper!(not_ok_ingredients_dir_create_error_json_response, "git", "ingredients_dir_create_error");
i18n_helper!(not_ok_language_name_not_found_json_response, "git", "language_name_not_found");
i18n_helper!(not_ok_new_repo_paths_error_json_response, "git", "new_repo_paths_error");
i18n_helper!(not_ok_metadata_template_load_error_json_response, "git", "metadata_template_load_error");
i18n_helper!(not_ok_metadata_template_write_error_json_response, "git", "metadata_template_write_error");
i18n_helper!(not_ok_gitea_response_not_json_json_response, "gitea", "response_not_json");
i18n_helper!(not_ok_gitea_server_read_error_json_response, "gitea", "server_read_error");
i18n_helper!(not_ok_backup_file_write_error_json_response, "burrito", "backup_file_write_error");
i18n_helper!(not_ok_app_state_write_error_json_response, "general", "app_state_write_error");
i18n_helper!(not_ok_repo_not_found_json_response, "general", "repo_not_found");
i18n_helper!(not_ok_directory_read_error_json_response, "general", "directory_read_error");
i18n_helper!(not_ok_target_parent_dirs_create_error_json_response, "general", "target_parent_dirs_create_error");
i18n_helper!(not_ok_content_dirs_create_error_json_response, "general", "content_dirs_create_error");
i18n_helper!(not_ok_unknown_endpoint_name_json_response, "general", "unknown_endpoint_name");
i18n_helper!(not_ok_metadata_parse_error_json_response, "general", "metadata_parse_error");
i18n_helper!(not_ok_metadata_load_error_json_response, "general", "metadata_load_error");
i18n_helper!(not_ok_burrito_metadata_shape_error_json_response, "general", "burrito_metadata_shape_error");
i18n_helper!(not_ok_metadata_to_json_error_json_response, "general", "metadata_to_json_error");
i18n_helper!(not_ok_metadata_write_error_json_response, "general", "metadata_write_error");
