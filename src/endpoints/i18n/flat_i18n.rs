use crate::utils::i18n::{i18n_object_entries, languages_with_english_fallback};
use crate::structs::AppSettings;
use crate::utils::files::load_json;
use crate::utils::paths::{i18n_path};
use crate::utils::response::{not_ok_i18n_json_response, ok_json_response};
use rocket::http::{ContentType, Status};
use rocket::response::status;
use rocket::{get, State};
use serde_json::Map;
use std::path::PathBuf;

/// *`GET /flat/<filter>`*
///
/// Typically mounted as **`/api/i18n/flat/<filter>`**
///
/// Returns a flat object containing each i18n key with the best match based on the language preference settings. The optional filter restricts the keys returned. So, for `/i18n/flat/flavors` the response might be
///
/// ```text
/// {
///   "flavors:names:parascriptural/x-bcvArticles": "Articles by Verse",
///   "flavors:names:parascriptural/x-bcvImages": "Images by Verse",
///   "flavors:names:parascriptural/x-bcvNotes": "Notes by Verse",
///   "flavors:names:parascriptural/x-videolinks": "Video Links",
///   "flavors:names:scripture/textTranslation": "Scripture (Text)"
/// }
/// ```
#[get("/flat/<filter..>")]
pub async fn flat_i18n(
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
                    "flat_parse_error",
                    vec!["i18n.json is not a JSON object".to_string()],
                );
            };
            let languages = languages_with_english_fallback(state);
            let mut flat = Map::new();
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
                    for (i18n_term, term_languages) in
                        i18n_object_entries(terms, &format!("{}:{}", i18n_type, i18n_subtype))
                    {
                        let term_entries: Vec<_> = i18n_object_entries(
                            term_languages,
                            &format!("{}:{}:{}", i18n_type, i18n_subtype, i18n_term),
                        )
                        .collect();
                        'user_lang: for user_language in languages.clone() {
                            for (i18n_language, translation) in term_entries.clone() {
                                // println!("{} {}", i18n_language, languages[0]);
                                if *i18n_language == user_language {
                                    let flat_key = format!(
                                        "{}:{}:{}",
                                        i18n_type.clone(),
                                        i18n_subtype.clone(),
                                        i18n_term.clone()
                                    );
                                    flat.insert(flat_key, translation.clone());
                                    break 'user_lang;
                                }
                            }
                        }
                    }
                }
            }
            ok_json_response(serde_json::to_string(&flat).unwrap())
        }
        Err(e) if e.kind() == std::io::ErrorKind::InvalidData => not_ok_i18n_json_response(
            state,
            Status::BadRequest,
            "i18n",
            "flat_parse_error",
            vec![e.to_string()],
        ),
        Err(e) => not_ok_i18n_json_response(
            state,
            Status::BadRequest,
            "i18n",
            "flat_read_error",
            vec![e.to_string()],
        ),
    }
}
