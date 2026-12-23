use crate::structs::{AppSettings, BurritoMetadata};
use crate::utils::files::{load_json, load_struct};
use crate::utils::burrito::{
    ingredients_metadata_from_files, ingredients_scopes_from_files, scopes_from_obs_template,
    scopes_from_plan,
};
use crate::utils::paths::{check_path_components, OS_SLASH, repo_metadata_path, repo_plan_path};
use crate::utils::response::{
    not_ok_bad_repo_json_response, not_ok_burrito_metadata_shape_error_json_response,
    not_ok_ingredients_metadata_error_json_response, not_ok_metadata_load_error_json_response,
    not_ok_metadata_parse_error_json_response,
    not_ok_metadata_to_json_error_json_response,
    not_ok_metadata_write_error_json_response, not_ok_i18n_json_response,
    ok_ok_json_response,
};
use rocket::http::{ContentType, Status};
use rocket::response::status;
use serde_json::json;
use rocket::{post, State};
use std::path::{Components, PathBuf};

/// *`POST /metadata/remake-ingredients/<repo_path>`*
///
/// Typically mounted as **`/api/burrito/metadata/remake-ingredients/<repo_path>`**
///
/// Remakes the ingredients section of the metadata for a repo, and its currentScope.
/// The scope comes from the translation plan (plan and audio flavors), from the OBS template (textStories), or from the ingredient files.

#[post("/metadata/remake-ingredients/<repo_path..>")]
#[allow(irrefutable_let_patterns)]
pub async fn remake_ingredients_metadata(
    state: &State<AppSettings>,
    repo_path: PathBuf,
) -> status::Custom<(ContentType, String)> {
    let path_components: Components<'_> = repo_path.components();
    let full_repo_path = format!(
        "{}{}{}",
        state.repo_dir.lock().expect("repo dir lock"),
        OS_SLASH,
        &repo_path.display().to_string()
    );
    if check_path_components(&mut path_components.clone())
        && std::fs::metadata(&full_repo_path).is_ok()
    {
        // Get metadata as struct
        let app_resources_dir = format!("{}", &state.app_resources_dir);
        let path_to_repo_metadata = repo_metadata_path(&full_repo_path);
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
        let new_ingredients =
            match ingredients_metadata_from_files(app_resources_dir.clone(), full_repo_path.clone()) {
                Ok(i) => i,
                Err(e) => {
                    return not_ok_ingredients_metadata_error_json_response(
                        state,
                        Status::InternalServerError,
                        vec![e.to_string()],
                    )
                }
            };
        *metadata_struct
            .ingredients
            .lock()
            .unwrap_or_else(|e| e.into_inner()) = new_ingredients;
        let flavor_name = match metadata_struct.r#type["flavorType"]["flavor"]["name"].as_str() {
            Some(name) => name.to_lowercase(),
            None => {
                return not_ok_burrito_metadata_shape_error_json_response(
                    state,
                    Status::InternalServerError,
                    vec!["flavorType/flavor/name".to_string()],
                )
            }
        };
        let new_current_scope;
        if flavor_name == "x-translationplan" || flavor_name == "audiotranslation" {
            // Read the plan as JSON
            let path_to_repo_plan = repo_plan_path(&full_repo_path);
            let plan_json = match load_json(&path_to_repo_plan) {
                Ok(v) => v,
                Err(e) => {
                    return not_ok_i18n_json_response(
                        state,
                        Status::InternalServerError,
                        "burrito",
                        "translation_plan_load_error",
                        vec![e.to_string()],
                    )
                }
            };
            // get the scopes info
            new_current_scope = match scopes_from_plan(plan_json) {
                Ok(s) => s,
                Err(e) => {
                    return not_ok_i18n_json_response(
                        state,
                        Status::InternalServerError,
                        "burrito",
                        "translation_plan_load_error",
                        vec![e.to_string()],
                    )
                }
            };
        } else if flavor_name == "textstories" {
            new_current_scope = match scopes_from_obs_template(&app_resources_dir) {
                Ok(s) => s,
                Err(e) => {
                    return not_ok_ingredients_metadata_error_json_response(
                        state,
                        Status::InternalServerError,
                        vec![e.to_string()],
                    )
                }
            };
        } else {
            new_current_scope =
                match ingredients_scopes_from_files(app_resources_dir, full_repo_path.clone()) {
                    Ok(s) => s,
                    Err(e) => {
                        return not_ok_ingredients_metadata_error_json_response(
                            state,
                            Status::InternalServerError,
                            vec![e.to_string()],
                        )
                    }
                };
        };
        match metadata_struct
            .r#type
            .get_mut("flavorType")
            .and_then(|v| v.as_object_mut())
        {
            Some(flavor_type_ob) => {
                // The schema requires currentScope for scripture and gloss, and makes it optional for the others.
                // An empty scope is not schema valid, so it is left out rather than written.
                let scope_is_optional = matches!(
                    flavor_type_ob.get("name").and_then(|v| v.as_str()),
                    Some("parascriptural") | Some("peripheral")
                );
                if scope_is_optional && new_current_scope.is_empty() {
                    flavor_type_ob.remove("currentScope");
                } else {
                    flavor_type_ob.insert("currentScope".to_string(), json!(new_current_scope));
                }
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
        ok_ok_json_response(state)
    } else {
        not_ok_bad_repo_json_response(state)
    }
}
