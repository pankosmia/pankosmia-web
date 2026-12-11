use crate::structs::AppSettings;
use crate::utils::burrito::{
    copy_gitignore_template, copy_vrs_template, ingredients_metadata_from_files,
    language_name_from_code, scopes_string_from_plan,
};
use crate::utils::files::paths_to_new_burrito;
use crate::utils::git::{add_and_commit_repo, init_repo};
use crate::utils::json_responses::make_bad_json_data_response;
use crate::utils::paths::{OS_SLASH, repo_metadata_path, repo_ingredients_dir, repo_plan_path};
use crate::utils::response::{
    not_ok_content_dirs_create_error_json_response,
    not_ok_ingredients_dir_create_error_json_response,
    not_ok_language_name_not_found_json_response, not_ok_ingredients_metadata_error_json_response, not_ok_metadata_to_json_error_json_response, not_ok_metadata_parse_error_json_response,
    not_ok_metadata_template_load_error_json_response,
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
use serde_json;
use serde_json::{json, Value};

/// *`POST /new-translation-plan-resource`*
///
/// Typically mounted as **`/api/git/new-translation-plan-resource`**
///
/// Creates a new, local x-translationplan* repo. It requires the following fields as a JSON body:
/// - content_name (string)
/// - content_abbr (string)
/// - copyright (null or string)
/// - content_language_code
/// - content_language_name (null or string)
/// - versification (null or string)
/// - branch_name(null or string)
/// - plan (null or string)
/// - script_direction (null or string)

#[derive(FromForm, Deserialize)]
pub struct NewTranslationPlanContentForm {
    pub content_name: String,
    pub content_abbr: String,
    pub copyright: Option<String>,
    pub content_language_code: String,
    pub content_language_name: Option<String>,
    pub versification: Option<String>,
    pub branch_name: Option<String>,
    pub plan: Option<String>,
    pub script_direction: Option<String>
}

#[post(
    "/new-translation-plan-resource",
    format = "json",
    data = "<json_form>"
)]
pub fn new_translation_plan_resource_repo(
    state: &State<AppSettings>,
    json_form: Json<NewTranslationPlanContentForm>,
) -> status::Custom<(ContentType, String)> {
    // Check template type exists
    let path_to_template = format!(
        "{}{}templates{}content_templates{}x-translationplan{}metadata.json",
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
            vec!["x-translationplan".to_string()],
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

    // Use default plan template or make supplied plan into a template
    let path_to_repo_plan = repo_plan_path(&path_to_new_repo);
    let mut plan_template_string = match json_form.plan.clone() {
        Some(p) => {
            let plan_value: Value = match serde_json::from_str(&p) {
                Ok(pv) => pv,
                Err(e) => {
                    return not_ok_i18n_json_response(
                        state,
                        Status::InternalServerError,
                        "git",
                        "plan_read_error",
                        vec![e.to_string()],
                    )
                }
            };
            let mut plan_value_object: serde_json::Map<String, Value> = match plan_value.as_object()
            {
                Some(pvo) => pvo.clone(),
                None => {
                    return not_ok_i18n_json_response(
                        state,
                        Status::InternalServerError,
                        "git",
                        "plan_not_map",
                        vec![],
                    )
                }
            };
            plan_value_object.insert(
                "name".to_string(),
                Value::String("%%CONTENTNAME%%".to_string()),
            );
            plan_value_object.insert(
                "description".to_string(),
                Value::String("%%CONTENTDESCRIPTION%%".to_string()),
            );
            plan_value_object.insert(
                "copyright".to_string(),
                Value::String("%%COPYRIGHT%%".to_string()),
            );
            plan_value_object.insert(
                "short_name".to_string(),
                Value::String("%%CONTENTABBR%%".to_string()),
            );
            plan_value_object.insert(
                "versification".to_string(),
                Value::String("%%CONTENTVERSIFICATION%%".to_string()),
            );
            plan_value_object.insert(
                "version".to_string(),
                Value::String("%%VERSION%%".to_string()),
            );
            Value::Object(plan_value_object).to_string()
        }
        None => {
            let path_to_plan_template = format!(
                "{}{}templates{}content_templates{}x-translationplan{}plan.json",
                &state.app_resources_dir,
                OS_SLASH,
                OS_SLASH,
                OS_SLASH,
                OS_SLASH,
            );
            match std::fs::read_to_string(&path_to_plan_template) {
                Ok(v) => v,
                Err(e) => {
                    return not_ok_i18n_json_response(
                        state,
                        Status::InternalServerError,
                        "git",
                        "plan_template_load_error",
                        vec![e.to_string()],
                    )
                }
            }
        }
    };
    // Substitute into plan template
    plan_template_string = plan_template_string
        .replace("%%CONTENTNAME%%", json_form.content_name.as_str())
        .replace("%%CONTENTDESCRIPTION%%", json_form.content_name.as_str())
        .replace(
            "%%COPYRIGHT%%",
            json_form
                .copyright
                .clone()
                .unwrap_or("unspecified".to_string())
                .as_str(),
        )
        .replace("%%CONTENTABBR%%", json_form.content_abbr.as_str())
        .replace(
            "%%CONTENTVERSIFICATION%%",
            json_form
                .versification
                .clone()
                .unwrap_or("org".to_string())
                .as_str(),
        )
        .replace("%%VERSION%%", "0.0.1");
    match std::fs::write(path_to_repo_plan, &plan_template_string) {
        Ok(_) => (),
        Err(e) => {
            return not_ok_i18n_json_response(
                state,
                Status::InternalServerError,
                "git",
                "plan_template_write_error",
                vec![e.to_string()],
            )
        }
    }

    // Copy VRS
    match copy_vrs_template(
        &state.app_resources_dir,
        &path_to_new_repo,
        &json_form.versification.clone().unwrap_or("eng".to_string()),
    ) {
        Ok(_) => {}
        Err(e) => {
            return not_ok_json_response(
                Status::InternalServerError,
                make_bad_json_data_response(format!("{}", e)),
            )
        }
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
    let ingredients_metadata_map = match ingredients_metadata_from_files(
        format!("{}", &state.app_resources_dir),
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
    let ingredients_metadata_string = match serde_json::to_string(&ingredients_metadata_map) {
        Ok(s) => s,
        Err(e) => {
            return not_ok_metadata_to_json_error_json_response(
                state,
                Status::InternalServerError,
                vec![e.to_string()],
            )
        }
    };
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
        )
        .replace("%%INGREDIENTS%%", ingredients_metadata_string.as_str());

    // Scope from plan
    let translation_plan_value = match serde_json::from_str::<Value>(&plan_template_string) {
        Ok(v) => v,
        Err(e) => {
            return not_ok_metadata_parse_error_json_response(
                state,
                Status::InternalServerError,
                vec![e.to_string()],
            )
        }
    };
    let scopes_string = match scopes_string_from_plan(translation_plan_value) {
        Ok(s) => s,
        Err(e) => {
            return not_ok_metadata_parse_error_json_response(
                state,
                Status::InternalServerError,
                vec![e.to_string()],
            )
        }
    };
    metadata_string = metadata_string.replace("%%SCOPE%%", scopes_string.as_str());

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
