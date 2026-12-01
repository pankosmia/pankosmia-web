use crate::structs::AppSettings;
use crate::utils::paths::os_slash_str;
use crate::utils::response::{not_ok_augmented_i18n_json_response, ok_json_response};
use rocket::http::{ContentType, Status};
use rocket::response::status;
use rocket::{get, State};
use serde_json::Value;
use std::collections::HashSet;

/// *`GET /used-languages`*
///
/// Typically mounted as **`/api/i18n/used-languages`**
///
/// Returns an array containing languages into which at least one term is translated.
///
/// `["en","fr"]`
#[get("/used-languages")]
pub async fn used_languages(state: &State<AppSettings>) -> status::Custom<(ContentType, String)> {
    let path_to_serve = state.working_dir.clone() + os_slash_str() + "i18n.json";
    match std::fs::read_to_string(path_to_serve) {
        Ok(v) => match serde_json::from_str::<Value>(v.as_str()) {
            Ok(sj) => {
                let mut used = HashSet::new();
                for (_, subtypes) in sj.as_object().unwrap() {
                    for (_, terms) in subtypes.as_object().unwrap() {
                        for (_, term_languages) in terms.as_object().unwrap() {
                            for (i18n_language, _) in term_languages.as_object().unwrap() {
                                used.insert(i18n_language.clone());
                            }
                        }
                    }
                }
                ok_json_response(serde_json::to_string(&used).unwrap())
            }
            Err(e) => not_ok_augmented_i18n_json_response(
                state,
                Status::BadRequest,
                "i18n",
                "flat_parse_error",
                vec![e.to_string()],
            ),
        },
        Err(e) => not_ok_augmented_i18n_json_response(
            state,
            Status::BadRequest,
            "i18n",
            "flat_read_error",
            vec![e.to_string()],
        ),
    }
}
