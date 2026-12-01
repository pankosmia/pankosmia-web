use crate::structs::AppSettings;
use crate::utils::client::Clients;
use crate::utils::files::write_user_settings;
use crate::utils::paths::os_slash_str;
use crate::utils::response::{
    not_ok_augmented_i18n_json_response,
    not_ok_augmented_user_settings_write_error_json_response,
    ok_ok_augmented_json_response,
};
use regex::Regex;
use rocket::http::{ContentType, Status};
use rocket::response::status;
use rocket::{post, State};
use std::path::PathBuf;

/// *`POST /languages/<lang>/<lang>/...`*
///
/// Typically mounted as **`/api/languages/<lang>/<lang>/...`**
///
/// Sets UI languages
#[post("/languages/<languages..>")]
pub fn post_languages(
    state: &State<AppSettings>,
    clients: &State<Clients>,
    languages: PathBuf,
) -> status::Custom<(ContentType, String)> {
    let language_vec: Vec<String> = languages
        .display()
        .to_string()
        .split(os_slash_str())
        .map(|s| s.to_string())
        .collect();
    if language_vec.len() == 0 {
        return not_ok_augmented_i18n_json_response(
            state,
            Status::BadRequest,
            "settings",
            "no_language_code",
            vec![],
        );
    }
    let lang_regex = Regex::new(r"^[a-z]{2,3}$").unwrap();
    for lang in &language_vec {
        match lang_regex.find(&lang) {
            Some(_) => {}
            None => {
                return not_ok_augmented_i18n_json_response(
                    state,
                    Status::BadRequest,
                    "settings",
                    "bad_language_code",
                    vec![lang.to_string()],
                )
            }
        }
    }
    *state.languages.lock().unwrap() = language_vec;
    match write_user_settings(&state, &clients) {
        Ok(_) => {}
        Err(e) => {
            return not_ok_augmented_user_settings_write_error_json_response(
                state,
                Status::BadRequest,
                vec![e.to_string()],
            )
        }
    }
    ok_ok_augmented_json_response(state)
}
