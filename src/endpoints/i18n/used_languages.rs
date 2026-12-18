use crate::utils::i18n::i18n_object_entries;
use crate::structs::AppSettings;
use crate::utils::files::load_json;
use crate::utils::paths::{i18n_path};
use crate::utils::response::{not_ok_i18n_json_response, ok_json_response};
use rocket::http::{ContentType, Status};
use rocket::response::status;
use rocket::{get, State};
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
    let path_to_serve = i18n_path(&state.working_dir);
    match load_json(&path_to_serve) {
        Ok(sj) => {
                let Some(root) = sj.as_object() else {
                    return not_ok_i18n_json_response(
                        state,
                        Status::BadRequest,
                        "i18n",
                        "flat_parse_error",
                        vec!["i18n.json is not a JSON object".to_string()],
                    );
                };
                let mut used = HashSet::new();
                for (i18n_type, subtypes) in root {
                    for (i18n_subtype, terms) in i18n_object_entries(subtypes, i18n_type) {
                        let location = format!("{}:{}", i18n_type, i18n_subtype);
                        for (i18n_term, term_languages) in i18n_object_entries(terms, &location) {
                            let term_location = format!("{}:{}", location, i18n_term);
                            for (i18n_language, _) in
                                i18n_object_entries(term_languages, &term_location)
                            {
                                used.insert(i18n_language.clone());
                            }
                        }
                    }
                }
                ok_json_response(serde_json::to_string(&used).unwrap())
            }
        Err(e) if e.kind() == std::io::ErrorKind::InvalidData => not_ok_i18n_json_response(
            state,
            Status::BadRequest,
            "i18n",
            "flat_parse_error",
            vec![e.to_string()],
        ),        Err(e) => not_ok_i18n_json_response(
            state,
            Status::BadRequest,
            "i18n",
            "flat_read_error",
            vec![e.to_string()],
        ),
    }
}
