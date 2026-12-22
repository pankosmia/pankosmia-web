use crate::structs::AppSettings;
use crate::utils::response::{not_ok_i18n_json_response, ok_ok_json_response};
use rocket::http::{ContentType, Status};
use rocket::response::status;
use rocket::{post, State};
use serde_json::Value;

/// Sets `setting_key` to `new_value` in the dev settings. Unknown keys are rejected.
fn update_dev_setting(
    state: &State<AppSettings>,
    setting_key: &str,
    new_value: Value,
) -> status::Custom<(ContentType, String)> {
    let mut dev_settings_inner = match state.dev_settings.lock() {
        Ok(v) => v,
        Err(e) => e.into_inner(),
    };
    let dev_settings_object = match dev_settings_inner.as_object_mut() {
        Some(v) => v,
        None => {
            return not_ok_i18n_json_response(
                state,
                Status::InternalServerError,
                "settings",
                "dev_settings_not_object",
                vec![],
            )
        }
    };
    if !dev_settings_object.contains_key(setting_key) {
        return not_ok_i18n_json_response(
            state,
            Status::BadRequest,
            "settings",
            "dev_setting_not_found",
            vec![setting_key.to_string()],
        );
    }
    dev_settings_object.insert(setting_key.to_string(), new_value);
    println!("{:?}", dev_settings_object);
    ok_ok_json_response(state)
}

/// *`POST /dev-setting/<setting_key>/<setting_value>`*
///
/// Typically mounted as **`/api/settings/dev-setting/<setting_key>/<setting_value>`**
///
/// Sets the value of a dev setting. setting_key must exist. setting_value is always a string, because it comes from the URL.
///
/// Prints new dev-server state, eg {"force_os": String("android")}
///
/// curl -X POST "http://localhost:19119/api/settings/dev-setting/force_os/android"
#[post("/dev-setting/<setting_key>/<setting_value>")]
pub fn post_dev_setting(
    state: &State<AppSettings>,
    setting_key: &str,
    setting_value: &str,
) -> status::Custom<(ContentType, String)> {
    update_dev_setting(state, setting_key, Value::String(setting_value.to_string()))
}

/// *`POST /dev-setting/<setting_key>`*
///
/// Typically mounted as **`/api/settings/dev-setting/<setting_key>`**
///
/// Clears the value of a dev setting. setting_key must exist
///
/// Prints new dev-server state, eg {"force_os": Null}
///
/// curl -X POST "http://localhost:19119/api/settings/dev-setting/force_os"
#[post("/dev-setting/<setting_key>")]
pub fn post_clear_dev_setting(
    state: &State<AppSettings>,
    setting_key: &str,
) -> status::Custom<(ContentType, String)> {
    update_dev_setting(state, setting_key, Value::Null)
}
