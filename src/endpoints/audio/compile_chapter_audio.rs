use crate::structs::AppSettings;
use crate::utils::json_responses::make_bad_json_data_response;
use crate::utils::paths::{check_path_components, os_slash_str};
use crate::utils::response::{
    not_ok_augmented_bad_repo_json_response, not_ok_augmented_ffmpeg_not_found_json_response,
    not_ok_augmented_repo_not_found_json_response, not_ok_augmented_i18n_json_response,
    not_ok_json_response, ok_ok_augmented_json_response,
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

/// *`POST /compile-chapter/<repo_path>`*
///
/// Typically mounted as **`/api/audio/compile-chapter/<repo_path>`**
///
/// Assemble un chapitre complet à partir des mp3 de paragraphes déjà rendus par
/// `compile_audio`. À appeler **après** avoir compilé chaque paragraphe.
///
/// Pour le chapitre `CC`, on scanne :
///   - `audio_content/[{book}/]{CC}-{PP}/{CC}-{PP}.mp3`
///
/// On concatène tous les paragraphes trouvés, triés par numéro de paragraphe,
/// en un seul mp3 :
///   - `audio_content/[{book}/]{CC}.mp3`
///
/// Les mp3 de paragraphes étant déjà aux normes door43 (mêmes sample rate /
/// canaux / bitrate), on utilise le démuxeur `concat` de ffmpeg en `-c copy` :
/// pas de ré-encodage, donc pas de perte de qualité.
///
/// Example body:
///
/// `{"chapter": 1}`  ou  `{"chapter": 1, "book": "tit"}`
#[derive(Deserialize)]
pub struct CompileChapterAudioForm {
    chapter: u32,
    book: Option<String>,
    ffmpeg_path: Option<String>,
}

#[post("/compile-chapter/<repo_path..>", format = "json", data = "<json_form>")]
pub fn compile_chapter_audio(
    state: &State<AppSettings>,
    repo_path: PathBuf,
    json_form: Json<CompileChapterAudioForm>,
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
    if !check_path_components(&mut path_components.clone()) {
        return not_ok_augmented_bad_repo_json_response(state);
    }

    let repo_dir = state.repo_dir.lock().unwrap().clone();
    let ingredients_dir = format!(
        "{}{}{}/ingredients",
        repo_dir,
        os_slash_str(),
        repo_path.display()
    );
    if !Path::new(&ingredients_dir).exists() {
        return not_ok_augmented_repo_not_found_json_response(
            state,
            Status::NotFound,
            vec![ingredients_dir.to_string()],
        );
    }

    let cc = format!("{:02}", json_form.chapter);
    let audio_content_dir = format!("{}/audio_content", ingredients_dir);

    let scan_dir = match &json_form.book {
        Some(b) if !b.is_empty() => format!("{}/{}", audio_content_dir, b),
        _ => audio_content_dir.clone(),
    };

    let entries = match std::fs::read_dir(&scan_dir) {
        Ok(e) => e,
        Err(e) => {
            return not_ok_augmented_i18n_json_response(
                state,
                Status::NotFound,
                "audio",
                "audio_content_not_found",
                vec![scan_dir.to_string(), e.to_string()],
            )
        }
    };

    let prefix = format!("{}-", cc);
    let mut paragraphs: Vec<(u32, String)> = Vec::new();
    for entry in entries.flatten() {
        if !entry.path().is_dir() {
            continue;
        }
        let name = entry.file_name().to_string_lossy().to_string();
        let pp = match name.strip_prefix(&prefix).and_then(|s| s.parse::<u32>().ok()) {
            Some(pp) => pp,
            None => continue,
        };
        let mp3 = format!("{}/{}/{}.mp3", scan_dir, name, name);
        if Path::new(&mp3).exists() {
            paragraphs.push((pp, mp3));
        }
    }

    if paragraphs.is_empty() {
        return not_ok_augmented_i18n_json_response(
            state,
            Status::BadRequest,
            "audio",
            "no_paragraph_mp3",
            vec![cc.to_string(), scan_dir.to_string()],
        );
    }
    paragraphs.sort_by_key(|(pp, _)| *pp);

    let list_body: String = paragraphs
        .iter()
        .map(|(_, p)| format!("file '{}'\n", p.replace('\'', "'\\''")))
        .collect();
    let list_path = std::env::temp_dir().join(format!(
        "pankosmia_chapter_{}_{}.txt",
        cc,
        std::process::id()
    ));
    if let Err(e) = std::fs::write(&list_path, list_body) {
        return not_ok_augmented_i18n_json_response(
            state,
            Status::InternalServerError,
            "audio",
            "concat_list_write_error",
            vec![e.to_string()],
        );
    }
    let list_path_str = list_path.to_string_lossy().to_string();

    let book_name = match &json_form.book {
        Some(b) if !b.is_empty() => b.clone(),
        _ => "".to_string(),
    };
    let cc_num: u32 = cc.trim().parse().expect("Chapter number must be a number");

    let output_name = if book_name.trim().is_empty() {
        format!("{:02}", cc_num)
    } else {
        format!("{}_{:03}", book_name.trim(), cc_num)
    };
    let output_path = format!("{}/{}.mp3", scan_dir, output_name);

    cmd.overwrite()
        .args(&["-f", "concat", "-safe", "0"])
        .input(list_path_str.as_str())
        .args(&["-c", "copy"])
        .output(&output_path);

    let run = (|| -> Result<(), String> {
        let mut child = cmd
            .spawn()
            .map_err(|e| format!("ffmpeg spawn error: {}", e))?;
        let iter = child
            .iter()
            .map_err(|e| format!("ffmpeg iter error: {}", e))?;
        for _ in iter {}
        Ok(())
    })();

    let _ = std::fs::remove_file(&list_path);

    if let Err(e) = run {
        return not_ok_json_response(
            Status::InternalServerError,
            make_bad_json_data_response(e),
        );
    }

    if Path::new(&output_path).exists() {
        ok_ok_augmented_json_response(state)
    } else {
        not_ok_augmented_i18n_json_response(
            state,
            Status::InternalServerError,
            "audio",
            "mp3_create_error",
            vec![output_path.to_string()],
        )
    }
}
