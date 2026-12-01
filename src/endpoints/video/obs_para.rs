use crate::structs::AppSettings;
use crate::utils::paths::{check_path_components, os_slash_str};
use crate::utils::response::{
    not_ok_augmented_bad_repo_json_response, not_ok_augmented_ffmpeg_not_found_json_response,
    not_ok_augmented_repo_not_found_json_response, not_ok_augmented_i18n_json_response,
    ok_ok_augmented_json_response,
};
use ffmpeg_sidecar::command::FfmpegCommand;
use ffmpeg_sidecar::version::ffmpeg_version;
use rocket::http::{ContentType, Status};
use rocket::response::status;
use rocket::serde::json::Json;
use rocket::{post, State};
use serde::Deserialize;
use std::path::Path;
use std::path::{Components, PathBuf};

/// *`POST /obs-para/<repo_path>`*
///
/// Typically mounted as **`/api/video/obs-para/<repo_path>`**
///
/// Construit la vidéo d'un paragraphe (image OBS + audio).
///
/// L'audio utilisé est, par défaut, le mp3 compilé par l'endpoint audio
/// (`compile_audio`), à savoir :
///   - `audio_content/[{book}/]{CC}-{PP}/{CC}-{PP}.mp3`
///
/// `audio_path` (optionnel, relatif à `ingredients/`) permet de surcharger ce
/// chemin si besoin.
///
/// Example body:
///
/// `{"story_n": 1, "para_n": 1}`  ou  `{"story_n": 1, "para_n": 1, "audio_path": "audio_content/01-01/01-01.mp3"}`

#[derive(Deserialize)]
pub struct ObsParaForm {
    story_n: i32,
    para_n: i32,
    audio_path: Option<String>,
    book: Option<String>,
    ffmpeg_path: Option<String>,
}

#[post("/obs-para/<repo_path..>", format = "json", data = "<json_form>")]
pub fn obs_para_video(
    state: &State<AppSettings>,
    repo_path: PathBuf,
    json_form: Json<ObsParaForm>,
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
        return not_ok_augmented_ffmpeg_not_found_json_response(state);
    };
    let path_components: Components<'_> = repo_path.components();
    if check_path_components(&mut path_components.clone()) {
        let repo_dir = state.repo_dir.lock().unwrap().clone();
        let repo_path = format!(
            "{}{}{}",
            &repo_dir,
            os_slash_str(),
            &repo_path.display().to_string()
        );

        // Verifier si le chemin est valide
        if !Path::new(&repo_path).exists() {
            return not_ok_augmented_repo_not_found_json_response(
                state,
                Status::NotFound,
                vec![repo_path.to_string()],
            );
        }

        // Formater story et para pour que les chiffres inferieurs a 10 aient un 0 devant
        let story_string = if json_form.story_n < 10 {
            format!("0{}", json_form.story_n)
        } else {
            json_form.story_n.to_string()
        };
        let para_string = if json_form.para_n < 10 {
            format!("0{}", json_form.para_n)
        } else {
            json_form.para_n.to_string()
        };

        let rel_audio_path = match &json_form.audio_path {
            Some(p) if !p.trim().is_empty() => p.clone(),
            _ => {
                let dir_name = format!("{}-{}", story_string, para_string);
                match &json_form.book {
                    Some(b) if !b.is_empty() => {
                        format!("audio_content/{}/{}/{}.mp3", b, dir_name, dir_name)
                    }
                    _ => format!("audio_content/{}/{}.mp3", dir_name, dir_name),
                }
            }
        };
        let audio_path = format!("{}/ingredients/{}", repo_path, rel_audio_path);

        if !Path::new(&audio_path).exists() {
            return not_ok_augmented_i18n_json_response(
                state,
                Status::NotFound,
                "video",
                "audio_file_not_found",
                vec![audio_path.to_string()],
            );
        }
        let images_path = format!(
            "{}/git.door43.org/uW/obs_images_360/ingredients/360px/obs-en-{}-{}.jpg",
            repo_dir, story_string, para_string
        );
        // Vérifier si le fichier image existe
        if !Path::new(&images_path).exists() {
            println!("Image file not found: {}", &images_path);
            return not_ok_augmented_i18n_json_response(
                state,
                Status::NotFound,
                "video",
                "image_file_not_found",
                vec![images_path.to_string()],
            );
        }

        // Création de la vidéo

        let video_content_path = format!("{}/ingredients/video_content", repo_path);
        if !Path::new(&video_content_path).exists() {
            std::fs::create_dir_all(&video_content_path).unwrap();
        }
        let video_path = format!(
            "{}/obs-para-{}-{}.mp4",
            video_content_path, story_string, para_string
        );

        // println!("Video path: {}", video_path);
        // Créer la vidéo et attendre la fin du traitement
        let iter = cmd
            .overwrite()
            .args(&["-loop", "1"])
            .args(&["-framerate", "25"])
            .input(&images_path)
            .input(&audio_path)
            .args(&["-shortest"])
            .codec_video("libx264")
            .pix_fmt("yuv420p")
            .args(&["-movflags", "+faststart"])
            .codec_audio("aac")
            .output(&video_path)
            // .print_command()
            .spawn()
            .unwrap()
            .iter()
            .unwrap();

        for _ in iter {
            // On consomme les événements/logs jusqu'à la fin
        }

        // Vérifier que le fichier a bien été créé
        if Path::new(&video_path).exists() {
            ok_ok_augmented_json_response(state)
        } else {
            not_ok_augmented_i18n_json_response(
                state,
                Status::InternalServerError,
                "video",
                "video_create_error",
                vec![video_path.to_string()],
            )
        }
    } else {
        not_ok_augmented_bad_repo_json_response(state)
    }
}
