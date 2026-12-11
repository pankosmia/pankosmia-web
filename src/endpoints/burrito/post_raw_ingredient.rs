use crate::structs::{AppSettings, BurritoMetadata};
use crate::utils::files::load_struct;
use crate::utils::paths::{check_path_components, check_path_string_components, OS_SLASH, repo_ingredient_path};
use crate::utils::response::{
    not_ok_backup_file_write_error_json_response,
    not_ok_bad_repo_json_response, not_ok_burrito_metadata_shape_error_json_response, not_ok_ingredients_metadata_error_json_response,
    not_ok_content_dirs_create_error_json_response,
    not_ok_metadata_load_error_json_response,
    not_ok_metadata_parse_error_json_response,
    not_ok_metadata_to_json_error_json_response,
    not_ok_metadata_write_error_json_response, not_ok_i18n_json_response,
    ok_ok_json_response,
};
use rocket::http::{ContentType, Status};
use rocket::response::status;
use rocket::serde::json::Json;
use rocket::{post, State};
use serde_json::{json, Value};
use std::path::{Components, PathBuf};
use crate::utils::burrito::{destination_parent, ingredients_metadata_from_files, ingredients_scopes_from_files};

/// *`POST /ingredient/raw/<repo_path>?ipath=my_burrito_path&update_ingredients&no_bak`*
///
/// Typically mounted as **`/api/burrito/ingredient/raw/<repo_path>?ipath=my_burrito_path&update_ingredients&no_bak`**
///
/// Writes a document, where the document is provided as JSON with a 'payload' key. The ipath parameter is required. There are two optional parameters:
/// - update_ingredients to rewrite the metadata (default is false)
/// - no_bak to not write bak files (default is true, ie do write bak file)

#[post(
    "/ingredient/raw/<repo_path..>?<ipath>&<update_ingredients>&<no_bak>",
    format = "json",
    data = "<json_form>"
)]
#[allow(irrefutable_let_patterns)]
pub async fn post_raw_ingredient(
    state: &State<AppSettings>,
    repo_path: PathBuf,
    ipath: String,
    update_ingredients: Option<String>,
    no_bak: Option<String>,
    json_form: Json<Value>,
) -> status::Custom<(ContentType, String)> {
    let path_components: Components<'_> = repo_path.components();
    let repo_dir = state.repo_dir.lock().expect("lock for repo dir");
    let full_repo_path =
        format!("{}{}{}", &repo_dir, OS_SLASH, &repo_path.display().to_string());
    if check_path_components(&mut path_components.clone())
        && check_path_string_components(ipath.clone())
        && std::fs::metadata(&full_repo_path).is_ok()
    {
        let destination = repo_ingredient_path(&full_repo_path, &ipath);
        let destination_parent = destination_parent(destination.clone());
        // Make subdirs if necessary
        if !std::path::Path::new(&destination_parent).exists() {
            match std::fs::create_dir_all(destination_parent) {
                Ok(_) => (),
                Err(e) => {
                    return not_ok_content_dirs_create_error_json_response(
                        state,
                        Status::InternalServerError,
                        vec![e.to_string()],
                    )
                }
            }
        }
        // Maybe make backup file
        if !no_bak.is_some() {
            let destination_backup_path = format!("{}.bak", &destination);
            if std::path::Path::new(&destination).exists() {
                match std::fs::rename(&destination, &destination_backup_path) {
                    Ok(_) => (),
                    Err(e) => {
                        return not_ok_backup_file_write_error_json_response(
                            state,
                            Status::InternalServerError,
                            vec![e.to_string()],
                        )
                    }
                }
            }
        }
        match json_form["payload"].as_str() {
        Some(p) => match std::fs::write(destination, p) {
            Ok(_) => {},
            Err(e) => return not_ok_i18n_json_response(
                state,
                Status::InternalServerError,
                "burrito",
                "file_write_error",
                vec![ipath.to_string(), e.to_string()],
            ),
        },
        None => return not_ok_i18n_json_response(
                state,
                Status::InternalServerError,
                "burrito",
                "payload_not_found",
                vec![format!("{:?}", json_form)],
            )
    };
        if update_ingredients.is_some() {
            // Get metadata as struct
            let app_resources_dir = format!("{}", &state.app_resources_dir);
            let path_to_repo_metadata = format!(
                "{}{}metadata.json",
                &full_repo_path,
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
            // Add ingredient record and currentScope value for USFM
            let new_ingredients = match ingredients_metadata_from_files(app_resources_dir.clone(), full_repo_path.clone()) {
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
            let new_current_scope = match ingredients_scopes_from_files(app_resources_dir, full_repo_path.clone()) {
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
        }
        ok_ok_json_response(state)
    } else {
        not_ok_bad_repo_json_response(state)
    }
}
