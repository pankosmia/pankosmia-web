use crate::structs::{
    AppSettings, BurritoMetadata, NewScriptureBookForm,
};
use crate::utils::burrito::{ingredients_metadata_from_files, ingredients_scopes_from_files};
use crate::utils::files::{load_json, load_struct};
use crate::utils::paths::{check_local_path_components, OS_SLASH};
use crate::utils::response::{
    not_ok_burrito_metadata_shape_error_json_response, not_ok_ingredients_metadata_error_json_response, not_ok_metadata_load_error_json_response,
    not_ok_metadata_parse_error_json_response,
    not_ok_metadata_to_json_error_json_response,
    not_ok_metadata_write_error_json_response,
    not_ok_bad_repo_json_response, not_ok_i18n_json_response, ok_ok_json_response,
};
use rocket::http::{ContentType, Status};
use rocket::response::status;
use rocket::serde::json::Json;
use rocket::{post, State};
use serde_json::{json, Value};
use std::path::{Components, PathBuf, Path};
use copy_dir::copy_dir;

/// *`POST /new-scripture-book/<repo_path>`*
///
/// Typically mounted as **`/api/git/new-scripture-book/<repo_path>`**
///
/// Adds a Scripture book to a local repo at the given repo path.
///
///  It requires the following fields as a JSON body:
/// - book_code (string)
/// - book_title (string)
/// - book_abbr (string)
/// - add_cv (boolean)
#[allow(irrefutable_let_patterns)]
#[post(
    "/new-scripture-book/<repo_path..>",
    format = "json",
    data = "<json_form>"
)]
pub async fn new_scripture_book(
    state: &State<AppSettings>,
    repo_path: PathBuf,
    json_form: Json<NewScriptureBookForm>,
) -> status::Custom<(ContentType, String)> {
    let path_components: Components<'_> = repo_path.components();
    if check_local_path_components(&mut path_components.clone()) {
        let app_resources_dir = format!("{}", &state.app_resources_dir);
        // Read metadata
        let repo_dir_path = state.repo_dir.lock().unwrap().clone();
        let repo_name = match path_components
            .skip(2)
            .next()
            .and_then(|c| c.as_os_str().to_str())
        {
            Some(name) => name,
            None => return not_ok_bad_repo_json_response(state),
        };
        let full_repo_dir = format!(
            "{}{}_local_{}_local_{}{}",
            repo_dir_path,
            OS_SLASH,
            OS_SLASH,
            OS_SLASH,
            &repo_name
        );
        let path_to_repo_metadata = format!(
            "{}{}metadata.json",
            full_repo_dir,
            OS_SLASH,
        );
        let mut metadata_struct: BurritoMetadata = match load_struct(&path_to_repo_metadata) {
            Ok(v) => v,
            Err(e) if e.kind() == std::io::ErrorKind::InvalidData => {
                return not_ok_metadata_parse_error_json_response(
                    state,
                    Status::InternalServerError,
                    vec![e.to_string()],
                );
            }
            Err(e) => {
                return not_ok_metadata_load_error_json_response(
                    state,
                    Status::InternalServerError,
                    vec![e.to_string()],
                )
            }
        };
        // Check new book isn't already there
        let new_ingredients_path = format!("ingredients/{}.usfm", &json_form.book_code);
        if let ingredients = metadata_struct.ingredients.lock().unwrap() {
            if ingredients.contains_key(&new_ingredients_path) {
                return not_ok_i18n_json_response(
                    state,
                    Status::BadRequest,
                    "git",
                    "book_exists_in_metadata",
                    vec![json_form.book_code.to_string()],
                );
            }
        }
        // Make USFM with optional cv
        let path_to_usfm_template = format!(
            "{}{}templates{}content_templates{}text_translation{}book.usfm",
            &state.app_resources_dir,
            OS_SLASH,
            OS_SLASH,
            OS_SLASH,
            OS_SLASH,
        );
        let mut usfm_string = match std::fs::read_to_string(&path_to_usfm_template) {
            Ok(v) => v,
            Err(e) => {
                return not_ok_i18n_json_response(
                    state,
                    Status::InternalServerError,
                    "git",
                    "usfm_template_load_error",
                    vec![e.to_string()],
                )
            }
        };
        usfm_string = usfm_string
            .replace("%%BOOKCODE%%", json_form.book_code.clone().as_str())
            .replace("%%BOOKNAME%%", json_form.book_title.clone().as_str())
            .replace("%%CONTENTNAME%%", &repo_name)
            .replace("%%BOOKABBR%%", json_form.book_abbr.clone().as_str());
        // - If ve
        if json_form.add_cv {
            // Path to VRS file in repo
            let path_to_repo_vrs = format!(
                "{}{}_local_{}_local_{}{}{}ingredients{}vrs.json",
                repo_dir_path,
                OS_SLASH,
                OS_SLASH,
                OS_SLASH,
                &repo_name,
                OS_SLASH,
                OS_SLASH,
            );
            // Does that repo VRS file exist?
            let repo_vrs_found = Path::new(&path_to_repo_vrs).is_file();
            if !repo_vrs_found {
                // If not -
                // -- do we have a vrs_name value? If not die
                let vrs_name = match json_form.vrs_name.clone() {
                    Some(v) => v,
                    None => {
                        return not_ok_i18n_json_response(
                            state,
                            Status::InternalServerError,
                            "git",
                            "no_vrs_ingredient",
                            vec![],
                        )
                    }
                };
                //    Get versification file as JSON
                let path_to_template_vrs = format!(
                    "{}{}templates{}content_templates{}vrs{}{}.json",
                    &state.app_resources_dir,
                    OS_SLASH,
                    OS_SLASH,
                    OS_SLASH,
                    OS_SLASH,
                    vrs_name,
                );
                // -- is there a template file for that vrs_name? If not die
                let template_vrs_found = Path::new(&path_to_template_vrs).is_file();
                if !template_vrs_found {
                    return not_ok_i18n_json_response(
                        state,
                        Status::InternalServerError,
                        "git",
                        "no_vrs_template",
                        vec![vrs_name.to_string()],
                    )
                };
                // -- copy from template to repo, and we're good to go
                match copy_dir(&path_to_template_vrs, &path_to_repo_vrs) {
                    Ok(_) => {}
                    Err(e) => {
                        return not_ok_i18n_json_response(
                            state,
                            Status::BadRequest,
                            "git",
                            "vrs_copy_error",
                            vec![e.to_string()],
                        )
                    }
                }
            }
            // Load versification file
            let versification_ob = match load_json(&path_to_repo_vrs) {
                Ok(j) => j,
                Err(e) => {
                    return not_ok_i18n_json_response(
                        state,
                        Status::InternalServerError,
                        "git",
                        "repo_versification_load_error",
                        vec![e.to_string()],
                    )
                }
            };
            // Generate cv USFM
            let mut cv_bits = Vec::new();
            let max_verses_ob = match &versification_ob["maxVerses"] {
                Value::Object(o) => o,
                _ => {
                    return not_ok_i18n_json_response(
                        state,
                        Status::InternalServerError,
                        "git",
                        "repo_max_verses_not_found",
                        vec![],
                    )
                }
            };
            let book_max_verses_arr =
                match &max_verses_ob[&json_form.book_code.clone()] {
                    Value::Array(a) => a,
                    _ => return not_ok_i18n_json_response(
                        state,
                        Status::InternalServerError,
                        "git",
                        "repo_book_max_verses_not_found",
                        vec![json_form.book_code.to_string()],
                    ),
                };
            let mut chapter_number = 0;
            for max_verse in book_max_verses_arr {
                chapter_number += 1;
                cv_bits.push(format!("\\c {}", chapter_number));
                cv_bits.push("\\p".to_string());
                let max_verse_number = match max_verse.as_str().and_then(|v| v.parse::<i32>().ok()) {
                    Some(n) => n,
                    None => {
                        return not_ok_i18n_json_response(
                            state,
                            Status::InternalServerError,
                            "git",
                            "repo_book_max_verses_not_found",
                            vec![json_form.book_code.to_string()],
                        )
                    }
                };
                for verse_number in 1..=max_verse_number {
                    cv_bits.push(format!("\\v {} ___", verse_number));
                }
            }
            // Insert
            usfm_string = usfm_string.replace("%%STUBCONTENT%%", cv_bits.join("\n").as_str());
        } else {
            usfm_string =
                usfm_string.replace("%%STUBCONTENT%%", "\\c 1\n\\p\n\\v 1\n___");
        }
        // Save USFM
        let path_to_new_book = format!(
            "{}{}_local_{}_local_{}{}{}ingredients{}{}.usfm",
            repo_dir_path,
            OS_SLASH,
            OS_SLASH,
            OS_SLASH,
            &repo_name,
            OS_SLASH,
            OS_SLASH,
            &json_form.book_code
        );
        match std::fs::write(path_to_new_book, &usfm_string) {
            Ok(_) => (),
            Err(e) => {
                return not_ok_i18n_json_response(
                    state,
                    Status::InternalServerError,
                    "git",
                    "usfm_write_error",
                    vec![e.to_string()],
                )
            }
        }
        // Add ingredient record and currentScope value for USFM
        let new_ingredients = match ingredients_metadata_from_files(app_resources_dir.clone(), full_repo_dir.clone()) {
            Ok(i) => i,
            Err(e) => {
                return not_ok_ingredients_metadata_error_json_response(
                    state,
                    Status::InternalServerError,
                    vec![e.to_string()],
                )
            }
        };
        *metadata_struct.ingredients.lock().unwrap_or_else(|e| e.into_inner()) = new_ingredients;
        let new_current_scope = match ingredients_scopes_from_files(app_resources_dir, full_repo_dir.clone()) {
            Ok(s) => s,
            Err(e) => {
                return not_ok_ingredients_metadata_error_json_response(
                    state,
                    Status::InternalServerError,
                    vec![e.to_string()],
                )
            }
        };
        match metadata_struct
            .r#type
            .get_mut("flavorType")
            .and_then(|v| v.as_object_mut())
        {
            Some(flavor_type_ob) => {
                flavor_type_ob.insert("currentScope".to_string(), json!(new_current_scope));
            }
            None => {
                return not_ok_burrito_metadata_shape_error_json_response(
                    state,
                    Status::InternalServerError,
                    vec!["flavorType".to_string()],
                )
            }
        }

        // Write metadata
        let metadata_output_string = match serde_json::to_string(&metadata_struct) {
            Ok(s) => s,
            Err(e) => {
                return not_ok_metadata_to_json_error_json_response(
                    state,
                    Status::InternalServerError,
                    vec![e.to_string()],
                )
            }
        };
        match std::fs::write(path_to_repo_metadata, &metadata_output_string) {
            Ok(_) => (),
            Err(e) => {
                return not_ok_metadata_write_error_json_response(
                    state,
                    Status::InternalServerError,
                    vec![e.to_string()],
                )
            }
        }
        // Add and commit
        ok_ok_json_response(state)
    } else {
        not_ok_bad_repo_json_response(state)
    }
}
