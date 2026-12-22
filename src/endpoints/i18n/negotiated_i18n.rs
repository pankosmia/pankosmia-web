use crate::utils::i18n::{i18n_object_entries, languages_with_english_fallback};
use crate::structs::AppSettings;
use crate::utils::files::load_json;
use crate::utils::paths::{i18n_path};
use crate::utils::response::{not_ok_i18n_json_response, ok_json_response};
use rocket::http::{ContentType, Status};
use rocket::response::status;
use rocket::{get, State};
use serde_json::{Map, Value};
use std::path::PathBuf;

/// *`GET /negotiated/<filter>`*
///
/// Typically mounted as **`/api/i18n/negotiated/<filter>`**
///
/// Returns a nested object containing each i18n key with the best match based on the language preference settings. The optional filter restricts the keys returned. So, for `/i18n/negotiated/flavors` the response might be
///
/// ```text
/// {
///   "flavors": {
///     "names": {
///       "parascriptural/x-bcvArticles": {
///         "language": "en",
///         "translation": "Articles by Verse"
///       },
///       "parascriptural/x-bcvImages": {
///         "language": "en",
///         "translation": "Images by Verse"
///       },
///       "parascriptural/x-bcvNotes": {
///         "language": "en",
///         "translation": "Notes by Verse"
///       },
///       "parascriptural/x-videolinks": {
///         "language": "en",
///         "translation": "Video Links"
///       },
///       "scripture/textTranslation": {
///         "language": "en",
///         "translation": "Scripture (Text)"
///       }
///     }
///   }
/// }
/// ```
#[get("/negotiated/<filter..>")]
pub async fn negotiated_i18n(
    state: &State<AppSettings>,
    filter: PathBuf,
) -> status::Custom<(ContentType, String)> {
    let path_to_serve = i18n_path(&state.working_dir);
    let filter_items: Vec<String> = filter
        .display()
        .to_string()
        .split('/')
        .map(String::from)
        .collect();
    if filter_items.len() > 2 {
        return not_ok_i18n_json_response(
            state,
            Status::BadRequest,
            "i18n",
            "filter_terms_count",
            vec![filter_items.len().to_string()],
        );
    }
    let mut type_filter: Option<String> = None;
    let mut subtype_filter: Option<String> = None;
    if filter_items.len() > 0 && filter_items[0] != "" {
        type_filter = Some(filter_items[0].clone());
        if filter_items.len() > 1 && filter_items[1] != "" {
            subtype_filter = Some(filter_items[1].clone());
        }
    }
    match load_json(&path_to_serve) {
        Ok(sj) => {
            let Some(root) = sj.as_object() else {
                return not_ok_i18n_json_response(
                    state,
                    Status::BadRequest,
                    "i18n",
                    "negotiated_parse_error",
                    vec!["i18n.json is not a JSON object".to_string()],
                );
            };
            let languages = languages_with_english_fallback(state);
            let mut negotiated = Map::new();
            for (i18n_type, subtypes) in root {
                // println!("{}", i18n_type);
                match type_filter.clone() {
                    Some(v) => {
                        if v != *i18n_type {
                            continue;
                        }
                    }
                    None => {}
                }
                let mut negotiated_types = Map::new();
                for (i18n_subtype, terms) in i18n_object_entries(subtypes, i18n_type) {
                    // println!("   {}", i18n_subtype);
                    match subtype_filter.clone() {
                        Some(v) => {
                            if v != *i18n_subtype {
                                continue;
                            }
                        }
                        None => {}
                    }
                    let mut negotiated_terms = Map::new();
                    for (i18n_term, term_languages) in
                        i18n_object_entries(terms, &format!("{}:{}", i18n_type, i18n_subtype))
                    {
                        // println!("      {}", i18n_term);
                        let mut negotiated_translations = Map::new();
                        let term_entries: Vec<_> = i18n_object_entries(
                            term_languages,
                            &format!("{}:{}:{}", i18n_type, i18n_subtype, i18n_term),
                        )
                        .collect();
                        'user_lang: for user_language in languages.clone() {
                            for (i18n_language, translation) in term_entries.clone() {
                                // println!("{} {}", i18n_language, languages[0]);
                                if *i18n_language == user_language {
                                    negotiated_translations.insert(
                                        "language".to_string(),
                                        Value::String(i18n_language.clone()),
                                    );
                                    negotiated_translations
                                        .insert("translation".to_string(), translation.clone());
                                    break 'user_lang;
                                }
                            }
                        }
                        negotiated_terms
                            .insert(i18n_term.clone(), Value::Object(negotiated_translations));
                    }
                    negotiated_types.insert(i18n_subtype.clone(), Value::Object(negotiated_terms));
                }
                negotiated.insert(i18n_type.clone(), Value::Object(negotiated_types));
            }
            ok_json_response(serde_json::to_string(&negotiated).unwrap())
        }
        Err(e) if e.kind() == std::io::ErrorKind::InvalidData => not_ok_i18n_json_response(
            state,
            Status::BadRequest,
            "i18n",
            "negotiated_parse_error",
            vec![e.to_string()],
        ),
        Err(e) => not_ok_i18n_json_response(
            state,
            Status::BadRequest,
            "i18n",
            "negotiated_read_error",
            vec![e.to_string()],
        ),
    }
}
