use crate::utils::i18n::i18n_object_entries;
use crate::structs::AppSettings;
use crate::utils::files::load_json;
use crate::utils::paths::{i18n_path};
use crate::utils::response::{not_ok_i18n_json_response, ok_json_response};
use rocket::http::{ContentType, Status};
use rocket::response::status;
use rocket::{get, State};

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
    let path_to_serve = i18n_path(&state.working_dir);
    match load_json(&path_to_serve) {
        Ok(sj) => {
            let mut untranslated: Vec<String> = Vec::new();
            let Some(root) = sj.as_object() else {
                return not_ok_i18n_json_response(
                    state,
                    Status::InternalServerError,
                    "i18n",
                    "untranslated_parse_error",
                    vec!["i18n.json is not a JSON object".to_string()],
                );
            };
            for (i18n_type, subtypes) in root {
                for (i18n_subtype, terms) in i18n_object_entries(subtypes, i18n_type) {
                    for (i18n_term, term_languages) in
                        i18n_object_entries(terms, &format!("{}:{}", i18n_type, i18n_subtype))
                    {
                        let location = format!("{}:{}:{}", i18n_type, i18n_subtype, i18n_term);
                        if !i18n_object_entries(term_languages, &location)
                            .any(|(language, _)| language == lang.as_str())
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
        Err(e) if e.kind() == std::io::ErrorKind::InvalidData => not_ok_i18n_json_response(
            state,
            Status::InternalServerError,
            "i18n",
            "untranslated_parse_error",
            vec![e.to_string()],
        ),
        Err(e) => not_ok_i18n_json_response(
            state,
            Status::InternalServerError,
            "i18n",
            "untranslated_read_error",
            vec![e.to_string()],
        ),
    }
}
