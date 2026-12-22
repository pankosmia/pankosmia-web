use crate::structs::AppSettings;

use crate::utils::paths::{check_path_components, join_path, repo_full_path, repo_ingredient_path};
use crate::utils::response::{
    not_ok_bad_repo_json_response, not_ok_ffmpeg_not_found_json_response,
    not_ok_i18n_json_response, not_ok_repo_not_found_json_response, ok_ok_json_response,
};
use ffmpeg_sidecar::command::FfmpegCommand;
use ffmpeg_sidecar::version::ffmpeg_version;
use rocket::http::{ContentType, Status};
use rocket::response::status;
use rocket::serde::json::Json;
use rocket::{post, State};
use serde::Deserialize;
use std::collections::BTreeMap;
use std::path::Path;
use std::path::{Components, PathBuf};

/// *`POST /obs-story/<repo_path>`*
///
/// Typically mounted as **`/api/video/obs-story/<repo_path>`**
///
/// Example body:
///
/// `{"story_n": 1, "from_para_n": 3, "to_para_n": 7}`

#[derive(Deserialize)]
pub struct ObsStoryForm {
    story_n: i32,
    from_para_n: Option<i32>,
    to_para_n: Option<i32>,
    ffmpeg_path: Option<String>,
}

#[post("/obs-story/<repo_path..>", format = "json", data = "<json_form>")]
pub fn obs_story_video(
    state: &State<AppSettings>,
    repo_path: PathBuf,
    json_form: Json<ObsStoryForm>,
) -> status::Custom<(ContentType, String)> {
    
    let ffmpeg_path = json_form
        .ffmpeg_path
        .as_deref()
        .map(str::trim)
        .unwrap_or("");
    let mut cmd = if ffmpeg_version().is_ok() {
        FfmpegCommand::new()
    } else if !ffmpeg_path.is_empty() {
        FfmpegCommand::new_with_path(ffmpeg_path)
    } else {
        return not_ok_ffmpeg_not_found_json_response(state);
    };
    let path_components: Components<'_> = repo_path.components();
    if check_path_components(&mut path_components.clone()) {
        let repo_dir = state.repo_dir.lock().unwrap().clone();
        let repo_path = repo_full_path(&repo_dir, &repo_path);

        // Verifier si le chemin est valide
        if !Path::new(&repo_path).exists() {
            return not_ok_repo_not_found_json_response(
                state,
                Status::NotFound,
                vec![repo_path.to_string()],
            );
        }
        let first_para = match json_form.from_para_n {
            Some(n) => n,
            None => 0
        };
        let last_para = match json_form.to_para_n {
            Some(n) => n,
            None => 50
        };
        // println!("Story {}, para(s) {}-{}", json_form.story_n, first_para, last_para);

        // Récupérer toutes les vidéos et filtrer
        let video_content_path = repo_ingredient_path(&repo_path, "video_content");
        // Créer un objet du type: {para_n: path}
        let mut video_map = BTreeMap::new();
        let video_dir_entries = match std::fs::read_dir(&video_content_path) {
            Ok(entries) => entries,
            Err(e) => {
                return not_ok_i18n_json_response(
                    state,
                    Status::NotFound,
                    "video",
                    "video_content_not_found",
                    vec![video_content_path.to_string(), e.to_string()],
                )
            }
        };
        for entry in video_dir_entries {
            let entry = entry.unwrap();
            let path = entry.path();
            if path.is_file() && path.extension().unwrap() == "mp4" {
                // Fichier du type obs-para-01-01.mp4
                let file_name = path.file_name().unwrap().to_str().unwrap();

                let story_n = match file_name.split("-").nth(2).unwrap().parse::<i32>() {
                    Ok(n) => n,
                    Err(_) => continue,
                };
                let para_n = match file_name.split("-").nth(3).unwrap().replace(".mp4", "").parse::<i32>() {
                    Ok(n) => n,
                    Err(_) => continue,
                };

                // Si le para_n est hors de la plage, on continue
                if para_n < first_para || para_n > last_para {
                    continue;
                }
                if story_n != json_form.story_n {
                    continue;
                }
                println!("Story n: {:?}, Para n: {:?}", story_n, para_n);
                video_map.insert(para_n, path);
            }
        }
        
		// Ajouter les inputs en arguments
		let mut args: Vec<String> = Vec::new();
        let mut concat_args = String::new();
		for (input_n, path) in video_map.values().enumerate() {
			args.push("-i".to_string());
			args.push(path.display().to_string());
            concat_args.push_str(format!("[{}:v][{}:a]", input_n, input_n).as_str());
		}
		args.push("-filter_complex".to_string());
		args.push(format!("{}concat=n={}:v=1:a=1[v][a]", concat_args, video_map.len()));
        args.push("-map".to_string());
        args.push("[v]".to_string());
        args.push("-map".to_string());
        args.push("[a]".to_string());
		let args_refs: Vec<&str> = args.iter().map(|s| s.as_str()).collect();
		println!("Args: {:?}", args);

        // // Créer la vidéo finale
        let video_path = join_path(&[&video_content_path, &format!("obs-story-{}.mp4", json_form.story_n)]);
        let video_writer = cmd
            .overwrite()
			.args(args_refs)
            .codec_video("libx264")
            .codec_audio("aac")
            .output(&video_path)
            .spawn().unwrap()
            .iter().unwrap();

        video_writer.for_each(|_| {});

        if Path::new(&video_path).exists() {
            ok_ok_json_response(state)
        } else {
            not_ok_i18n_json_response(
                state,
                Status::InternalServerError,
                "video",
                "video_create_error",
                vec![video_path.to_string()],
            )
        }
    } else {
        not_ok_bad_repo_json_response(state)
    }
}
