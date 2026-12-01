use crate::structs::AppSettings;
use crate::utils::paths::os_slash_str;
use crate::utils::response::{not_ok_augmented_i18n_json_response, ok_json_response};
use rocket::http::{ContentType, Status};
use rocket::response::status;
use rocket::{get, State};
use serde_json::Value;

/// *`GET /untranslated/<lang>`*
///
/// Typically mounted as **`/api/i18n/untranslated/<lang>`**
///
/// Returns an array containing terms that are untranslated in the given language. So, for `/i18n/untranslated/de` the response might be
///
/// ```text
/// [
///   "components:framework:no_entry_if_offline",
///   "components:header:goto_local_projects_menu_item",
///   ...
/// ]
/// ````
#[get("/untranslated/<lang>")]
pub async fn untranslated_i18n(
    state: &State<AppSettings>,
    lang: String,
) -> status::Custom<(ContentType, String)> {
    let path_to_serve = state.working_dir.clone() + os_slash_str() + "i18n.json";
    match std::fs::read_to_string(path_to_serve) {
        Ok(v) => {
            match serde_json::from_str::<Value>(v.as_str()) {
                Ok(sj) => {
                    let mut untranslated: Vec<String> = Vec::new();
                    for (i18n_type, subtypes) in sj.as_object().unwrap() {
                        // println!("{}", i18n_type);
                        for (i18n_subtype, terms) in subtypes.as_object().unwrap() {
                            // println!("   {}", i18n_subtype);
                            for (i18n_term, term_languages) in terms.as_object().unwrap() {
                                // println!("      {}", i18n_term);
                                if !term_languages
                                    .as_object()
                                    .unwrap()
                                    .contains_key(lang.as_str())
                                {
                                    let flat_key = format!(
                                        "{}:{}:{}",
                                        i18n_type.clone(),
                                        i18n_subtype.clone(),
                                        i18n_term.clone()
                                    );
                                    untranslated.push(flat_key);
                                }
                            }
                        }
                    }
                    ok_json_response(serde_json::to_string(&untranslated).unwrap())
                }
                Err(e) => not_ok_augmented_i18n_json_response(
                    state,
                    Status::InternalServerError,
                    "i18n",
                    "untranslated_parse_error",
                    vec![e.to_string()],
                ),
            }
        }
        Err(e) => not_ok_augmented_i18n_json_response(
            state,
            Status::InternalServerError,
            "i18n",
            "untranslated_read_error",
            vec![e.to_string()],
        ),
    }
}
