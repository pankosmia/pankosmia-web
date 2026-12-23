use crate::structs::AppSettings;
use crate::utils::burrito::{
    copy_gitignore_template, copy_vrs_template, ingredients_metadata_from_files, language_name_from_code, scopes_from_plan,
};
use crate::utils::files::paths_to_new_burrito;
use crate::utils::git::{add_and_commit_repo, init_repo};
use crate::utils::json_responses::make_bad_json_data_response;
use crate::utils::paths::{OS_SLASH, repo_metadata_path, repo_ingredients_dir, repo_plan_path};
use crate::utils::response::{
    not_ok_content_dirs_create_error_json_response,
    not_ok_ingredients_dir_create_error_json_response,
    not_ok_language_name_not_found_json_response,
    not_ok_ingredients_metadata_error_json_response, not_ok_metadata_parse_error_json_response,
    not_ok_metadata_to_json_error_json_response, not_ok_metadata_template_load_error_json_response,
    not_ok_metadata_template_write_error_json_response,
    not_ok_i18n_json_response, not_ok_new_repo_paths_error_json_response, not_ok_json_response,
    ok_ok_json_response,
};
use crate::utils::time::utc_now_timestamp_string;
use rocket::http::{ContentType, Status};
use rocket::response::status;
use rocket::serde::json::Json;
use rocket::serde::Deserialize;
use rocket::{post, FromForm, State};
use serde_json::{json, Value};

#[derive(FromForm, Deserialize)]
pub struct NewAudioTranslationContentForm {
    pub content_name: String,
    pub content_abbr: String,
    pub copyright: Option<String>,
    pub content_language_code: String,
    pub content_language_name: Option<String>,
    pub versification: String,
    pub branch_name: Option<String>,
    pub script_direction: Option<String>,
    pub plan: Option<String>,
}

/// *`POST /new-audio-translation`*
///
/// Typically mounted as **`/api/git/new-audio-translation`**
///
/// Creates a new, local audioTranslation repo. It requires the following fields as a JSON body:
/// - content_name (string)
/// - content_abbr (string)
/// - content_language_code
/// - content_language_name (optional)
/// - versification (string)
/// - branch_name (null or string)
/// - script_direction (null or string)
/// - plan (null or string, a translation plan as JSON, which is written to ingredients/plan.json)
#[post("/new-audio-translation", format = "json", data = "<json_form>")]
pub fn new_audio_translation_repo(
    state: &State<AppSettings>,
    json_form: Json<NewAudioTranslationContentForm>,
) -> status::Custom<(ContentType, String)> {
    // Check template type exists
    let path_to_template = format!(
        "{}{}templates{}content_templates{}audio_translation{}metadata.json",
        &state.app_resources_dir,
        OS_SLASH,
        OS_SLASH,
        OS_SLASH,
        OS_SLASH,
    );
    if !std::path::Path::new(&path_to_template).is_file() {
        return not_ok_i18n_json_response(
            state,
            Status::BadRequest,
            "git",
            "metadata_template_not_found",
            vec!["audio_translation".to_string()],
        );
    }

    let language_name = match language_name_from_code(
        &state.app_resources_dir,
        json_form.content_language_code.clone(),
        json_form.content_language_name.clone(),
    ) {
        Ok(v) => v,
        Err(e) => {
            return not_ok_language_name_not_found_json_response(
                state,
                Status::BadRequest,
                vec![json_form.content_language_code.to_string(), e.to_string()],
            );
        }
    };
    let (path_to_new_repo_parent, path_to_new_repo) =
        match paths_to_new_burrito(&state.repo_dir.lock().unwrap(), &json_form.content_abbr) {
            Ok(tup) => tup,
            Err(e) => {
                return not_ok_new_repo_paths_error_json_response(
                    state,
                    Status::BadRequest,
                    vec![e.to_string()],
                )
            }
        };

    // Make parents?
    match std::fs::create_dir_all(path_to_new_repo_parent) {
        Ok(_) => (),
        Err(e) => {
            return not_ok_content_dirs_create_error_json_response(
                state,
                Status::InternalServerError,
                vec![e.to_string()],
            )
        }
    }
    let new_repo = match init_repo(&path_to_new_repo, json_form.branch_name.clone()) {
        Ok(r) => r,
        Err(e) => {
            return status::Custom(
                Status::InternalServerError,
                (
                    ContentType::JSON,
                    make_bad_json_data_response(format!("{}", e)),
                ),
            )
        }
    };
    // Make ingredients dir
    let path_to_ingredients = repo_ingredients_dir(&path_to_new_repo);
    match std::fs::create_dir(&path_to_ingredients) {
        Ok(_) => (),
        Err(e) => {
            return not_ok_ingredients_dir_create_error_json_response(
                state,
                Status::InternalServerError,
                vec![e.to_string()],
            )
        }
    }

    match copy_gitignore_template(&state.app_resources_dir, &path_to_new_repo) {
        Ok(_) => {}
        Err(e) => {
            return not_ok_json_response(
                Status::InternalServerError,
                make_bad_json_data_response(format!("{}", e)),
            )
        }
    };

    match copy_vrs_template(
        &state.app_resources_dir,
        &path_to_new_repo,
        &json_form.versification,
    ) {
        Ok(_) => {}
        Err(e) => {
            return not_ok_json_response(
                Status::InternalServerError,
                make_bad_json_data_response(format!("{}", e)),
            )
        }
    };

    // Write the plan, if supplied
    let plan_value: Option<Value> = match json_form.plan.as_ref() {
        Some(plan_string) => {
            let value = match serde_json::from_str::<Value>(plan_string) {
                Ok(v) if v.is_object() => v,
                Ok(_) => {
                    return not_ok_i18n_json_response(
                        state,
                        Status::BadRequest,
                        "git",
                        "plan_not_map",
                        vec![],
                    )
                }
                Err(e) => {
                    return not_ok_i18n_json_response(
                        state,
                        Status::BadRequest,
                        "git",
                        "plan_read_error",
                        vec![e.to_string()],
                    )
                }
            };
            if let Err(e) = std::fs::write(repo_plan_path(&path_to_new_repo), plan_string) {
                return not_ok_i18n_json_response(
                    state,
                    Status::InternalServerError,
                    "git",
                    "plan_template_write_error",
                    vec![e.to_string()],
                );
            }
            Some(value)
        }
        None => None,
    };

    // Read and customize metadata
    let mut metadata_string = match std::fs::read_to_string(&path_to_template) {
        Ok(v) => v,
        Err(e) => {
            return not_ok_metadata_template_load_error_json_response(
                state,
                Status::InternalServerError,
                vec![e.to_string()],
            )
        }
    };
    let now_time = utc_now_timestamp_string();
    let language_json = json!(
        {
            "tag": &json_form.content_language_code,
            "name": {
                "en": &language_name,
            },
            "scriptDirection": &json_form.script_direction.clone().unwrap_or("ltr".to_string())
        }
    );
    metadata_string = metadata_string
        .replace("%%ABBR%%", json_form.content_abbr.as_str())
        .replace("%%CONTENT_NAME%%", json_form.content_name.as_str())
        .replace(
            "%%COPYRIGHT%%",
            json_form
                .copyright
                .clone()
                .unwrap_or("unspecified".to_string())
                .as_str(),
        )
        .replace("%%CREATED_TIMESTAMP%%", now_time.to_string().as_str())
        .replace(
            "%%LANGUAGE%%",
            language_json.to_string()
                .as_str(),
        );

    // The metadata ingredients must reflect the files in the ingredients directory
    let mut metadata_value = match serde_json::from_str::<Value>(&metadata_string) {
        Ok(v) => v,
        Err(e) => {
            return not_ok_metadata_parse_error_json_response(
                state,
                Status::InternalServerError,
                vec![e.to_string()],
            )
        }
    };
    let ingredients_metadata_map = match ingredients_metadata_from_files(
        state.app_resources_dir.clone(),
        path_to_new_repo.clone(),
    ) {
        Ok(m) => m,
        Err(e) => {
            return not_ok_ingredients_metadata_error_json_response(
                state,
                Status::InternalServerError,
                vec![e.to_string()],
            )
        }
    };
    metadata_value["ingredients"] = match serde_json::to_value(&ingredients_metadata_map) {
        Ok(v) => v,
        Err(e) => {
            return not_ok_metadata_to_json_error_json_response(
                state,
                Status::InternalServerError,
                vec![e.to_string()],
            )
        }
    };
    if let Some(plan) = plan_value {
        let scopes = match scopes_from_plan(plan) {
            Ok(s) => s,
            Err(e) => {
                return not_ok_metadata_parse_error_json_response(
                    state,
                    Status::InternalServerError,
                    vec![e.to_string()],
                )
            }
        };
        metadata_value["type"]["flavorType"]["currentScope"] = json!(scopes);
    }
    let metadata_string = match serde_json::to_string_pretty(&metadata_value) {
        Ok(s) => s,
        Err(e) => {
            return not_ok_metadata_to_json_error_json_response(
                state,
                Status::InternalServerError,
                vec![e.to_string()],
            )
        }
    };

    // Write metadata
    let path_to_repo_metadata = repo_metadata_path(&path_to_new_repo);
    match std::fs::write(path_to_repo_metadata, metadata_string) {
        Ok(_) => (),
        Err(e) => {
            return not_ok_metadata_template_write_error_json_response(
                state,
                Status::InternalServerError,
                vec![e.to_string()],
            )
        }
    }
    match add_and_commit_repo(new_repo, &"Initial Commit".to_string()) {
        Ok(_) => {}
        Err(e) => {
            return not_ok_json_response(
                Status::InternalServerError,
                make_bad_json_data_response(format!("{}", e)),
            )
        }
    };
    ok_ok_json_response(state)
}
