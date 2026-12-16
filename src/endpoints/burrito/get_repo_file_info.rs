use crate::structs::AppSettings;
use crate::utils::paths::{check_path_components, OS_SLASH, repo_ingredient_path};
use crate::utils::response::{
    not_ok_bad_repo_json_response, not_ok_i18n_json_response, ok_json_response,
};
use rocket::http::{ContentType, Status};
use rocket::response::status;
use rocket::{get, State};
use std::path::{Components, Path, PathBuf};
use walkdir::WalkDir;
use serde_json::json;

/// *`GET /paths-info/<repo_path>`*
///
/// Typically mounted as **`/api/burrito/paths-info/<repo_path>`**
///
/// Returns an array of objects containing path, size and update time for ingredient paths (not indexed ingredients) in a repo. Hidden files and directories are ignored. Returns 404 if the repo does not exist, and an empty array if the repo has no ingredients directory.

#[get("/paths-info/<repo_path..>")]
pub async fn get_repo_file_paths_info(
    state: &State<AppSettings>,
    repo_path: PathBuf,
) -> status::Custom<(ContentType, String)> {
    let path_components: Components<'_> = repo_path.components();
    if check_path_components(&mut path_components.clone()) {
        let full_repo_path = format!("{}{}{}", state.repo_dir.lock().unwrap().clone(), OS_SLASH, repo_path.display());
        if !Path::new(&full_repo_path).is_dir() {
            return not_ok_i18n_json_response(
                state,
                Status::NotFound,
                "burrito",
                "repo_not_located",
                vec![],
            );
        }
        let full_repo_dir = repo_ingredient_path(&full_repo_path, "");
        if !Path::new(&full_repo_dir).exists() {
            return ok_json_response("[]".to_string());
        }
        let mut paths = Vec::new();
        for entry in WalkDir::new(&full_repo_dir) {
            let entry_string = match entry {
                Ok(ent) => ent.path().display().to_string(),
                Err(e) => {
                    return not_ok_i18n_json_response(
                        state,
                        Status::BadRequest,
                        "burrito",
                        "entry_read_error",
                        vec![e.to_string()],
                    );
                }
            };
            if Path::new(&entry_string).is_file() {
                let truncated_entry_string = entry_string.replace(&full_repo_dir, "");
                if !truncated_entry_string.starts_with(".")
                    && !truncated_entry_string.ends_with(".bak")
                    && !truncated_entry_string.contains(format!("{}.", OS_SLASH).as_str())
                {
                    let path_path = truncated_entry_string.replace("\\", "/");
                    let path_metadata = std::fs::metadata(&entry_string).expect("path metadata");
                    let path_length = path_metadata.len();
                    let path_time = path_metadata.modified().expect("path time").duration_since(std::time::SystemTime::UNIX_EPOCH).expect("path duration").as_secs();
                    paths.push(json!({"path": path_path, "size": path_length, "modified_epoch": path_time}));
                }
            }
        }
        ok_json_response(serde_json::to_string(&paths).unwrap())
    } else {
        not_ok_bad_repo_json_response(state)
    }
}
