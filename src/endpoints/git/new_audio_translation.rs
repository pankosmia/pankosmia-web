use crate::structs::AppSettings;
use crate::utils::burrito::{copy_gitignore_template, copy_vrs_template, language_name_from_code};
use crate::utils::files::paths_to_new_burrito;
use crate::utils::git::{add_and_commit_repo, init_repo};
use crate::utils::json_responses::make_bad_json_data_response;
use crate::utils::paths::os_slash_str;
use crate::utils::response::{
    not_ok_augmented_content_dirs_create_error_json_response,
    not_ok_augmented_ingredients_dir_create_error_json_response,
    not_ok_augmented_language_name_not_found_json_response,
    not_ok_augmented_metadata_template_load_error_json_response,
    not_ok_augmented_metadata_template_write_error_json_response,
    not_ok_augmented_i18n_json_response, not_ok_augmented_new_repo_paths_error_json_response, not_ok_json_response,
    ok_ok_augmented_json_response,
};
use crate::utils::time::utc_now_timestamp_string;
use rocket::http::{ContentType, Status};
use rocket::response::status;
use rocket::serde::json::Json;
use rocket::serde::Deserialize;
use rocket::{post, FromForm, State};
use serde_json::json;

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
#[post("/new-audio-translation", format = "json", data = "<json_form>")]
pub fn new_audio_translation_repo(
    state: &State<AppSettings>,
    json_form: Json<NewAudioTranslationContentForm>,
) -> status::Custom<(ContentType, String)> {
    // Check template type exists
    let path_to_template = format!(
        "{}{}templates{}content_templates{}audio_translation{}metadata.json",
        &state.app_resources_dir,
        os_slash_str(),
        os_slash_str(),
        os_slash_str(),
        os_slash_str(),
    );
    if !std::path::Path::new(&path_to_template).is_file() {
        return not_ok_augmented_i18n_json_response(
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
            return not_ok_augmented_language_name_not_found_json_response(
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
                return not_ok_augmented_new_repo_paths_error_json_response(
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
            return not_ok_augmented_content_dirs_create_error_json_response(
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
    let path_to_ingredients = format!("{}{}ingredients", path_to_new_repo, os_slash_str(),);
    match std::fs::create_dir(&path_to_ingredients) {
        Ok(_) => (),
        Err(e) => {
            return not_ok_augmented_ingredients_dir_create_error_json_response(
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

    // Read and customize metadata
    let mut metadata_string = match std::fs::read_to_string(&path_to_template) {
        Ok(v) => v,
        Err(e) => {
            return not_ok_augmented_metadata_template_load_error_json_response(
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
            serde_json::to_string(&language_json)
                .expect("language json")
                .as_str(),
        );

    // Write metadata
    let path_to_repo_metadata = format!("{}{}metadata.json", &path_to_new_repo, os_slash_str());
    match std::fs::write(path_to_repo_metadata, metadata_string) {
        Ok(_) => (),
        Err(e) => {
            return not_ok_augmented_metadata_template_write_error_json_response(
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
    ok_ok_augmented_json_response(state)
}
