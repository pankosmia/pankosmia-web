use crate::structs::AppSettings;
use crate::utils::client::Clients;
use crate::utils::files::write_user_settings;
use crate::utils::paths::OS_SLASH;
use crate::utils::response::{
    not_ok_i18n_json_response,
    not_ok_user_settings_write_error_json_response,
    ok_ok_json_response,
};
use regex::Regex;
use rocket::http::{ContentType, Status};
use rocket::response::status;
use rocket::{post, State};
use std::path::PathBuf;

/// *`POST /languages/<lang>/<lang>/...`*
///
/// Typically mounted as **`/api/settings/languages/<lang>/<lang>/...`**
///
/// Sets UI languages, in order of preference. At least one language is required.
///
/// If `en` is not in the list it is added at the end as a fallback, since all terms have English i18n.
#[post("/languages/<languages..>")]
pub fn post_languages(
    state: &State<AppSettings>,
    clients: &State<Clients>,
    languages: PathBuf,
) -> status::Custom<(ContentType, String)> {
    let language_vec: Vec<String> = languages
        .display()
        .to_string()
        .split(OS_SLASH)
        .filter(|s| !s.is_empty())
        .map(|s| s.to_string())
        .collect();
    if language_vec.is_empty() {
        return not_ok_i18n_json_response(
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
                return not_ok_i18n_json_response(
                    state,
                    Status::BadRequest,
                    "settings",
                    "bad_language_code",
                    vec![lang.to_string()],
                )
            }
        }
    }
    let mut language_vec = language_vec;
    if !language_vec.contains(&"en".to_string()) {
        language_vec.push("en".to_string());
    }
    *state.languages.lock().unwrap() = language_vec;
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
