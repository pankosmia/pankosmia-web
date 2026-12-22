use crate::structs::{AppSettings, Typography};
use crate::utils::client::Clients;
use crate::utils::files::write_user_settings;
use crate::utils::response::{
    not_ok_i18n_json_response, not_ok_user_settings_write_error_json_response,
    ok_ok_json_response,
};
use regex::Regex;
use crate::MsgQueue;
use rocket::http::{ContentType, Status};
use rocket::response::status;
use rocket::{post, State};
use std::collections::BTreeMap;

const VALID_SIZES: [&str; 5] = ["x-small", "small", "medium", "large", "x-large"];

/// *`POST /typography/<font_set>/<size>/<direction>`*
///
/// Typically mounted as **`/api/settings/typography/<font_set>/<size>/<direction>`**
///
/// Sets UI typography and interface direction
///
/// `font_set` must be a valid CSS class name (ASCII) and must not contain `--`.
///
/// `size` must be one of `x-small`, `small`, `medium`, `large` or `x-large`.
///
/// `direction` must be `ltr` or `rtl`.
///
/// Returns 400 and leaves the settings unchanged if any value is invalid.
#[allow(irrefutable_let_patterns)]
#[post("/typography/<font_set>/<size>/<direction>")]
pub fn post_typography(
    state: &State<AppSettings>,
    clients: &State<Clients>,
    msgs: &State<MsgQueue>,
    font_set: &str,
    size: &str,
    direction: &str,
) -> status::Custom<(ContentType, String)> {
    let font_set_regex = Regex::new(r"^-?[A-Za-z_][A-Za-z0-9_-]*$").unwrap();
    if !font_set_regex.is_match(font_set) || font_set.contains("--") {
        return not_ok_i18n_json_response(
            state,
            Status::BadRequest,
            "settings",
            "bad_typography_font_set",
            vec![font_set.to_string()],
        );
    }
    if !VALID_SIZES.contains(&size) {
        return not_ok_i18n_json_response(
            state,
            Status::BadRequest,
            "settings",
            "bad_typography_size",
            vec![size.to_string()],
        );
    }
    if direction != "ltr" && direction != "rtl" {
        return not_ok_i18n_json_response(
            state,
            Status::BadRequest,
            "settings",
            "bad_typography_direction",
            vec![direction.to_string()],
        );
    }
    if let mut typo_inner = state.typography.lock().unwrap() {
        let mut existing_features = BTreeMap::new();
        for (key, value) in &mut typo_inner.features {
            existing_features.insert(key.to_string(), value.to_vec());
        }
        *typo_inner = Typography {
            font_set: font_set.to_string(),
            size: size.to_string(),
            direction: direction.to_string(),
            features: existing_features,
        };
        msgs.lock()
            .unwrap()
            .push_back("info--3--typography--change".to_string());
    }
    match write_user_settings(&state, &clients) {
        Ok(_) => {}
        Err(e) => {
            return not_ok_user_settings_write_error_json_response(
                state,
                Status::BadRequest,
                vec![e.to_string()],
            )
        }
    }
    ok_ok_json_response(state)
}
