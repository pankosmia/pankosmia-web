use crate::common::{copy_repo, json_body, make_client, make_test_conf, require_ffmpeg, working_repo_path, FR_OBS};

use pankosmia_web::rocket as my_rocket;
use rocket::http::{ContentType, Status};
use rocket::local::blocking::Client;
use serde_json::{json, Value};
use serial_test::serial;
use std::fs;
use std::path::{absolute, Path};

// These tests need ffmpeg on the PATH and are skipped without it.

/// POST a JSON body, returning the status and the JSON response
fn post_json(client: &Client, url: &str, body: Value) -> (Status, Value) {
    let response = client
        .post(url.to_string())
        .header(ContentType::JSON)
        .body(body.to_string())
        .dispatch();
    let status = response.status();
    (status, json_body(response))
}

fn compile(client: &Client, paragraph: u32) {
    let (status, body) = post_json(
        client,
        &format!("/api/audio/compile/{}", FR_OBS),
        json!({"chapter": 1, "paragraph": paragraph}),
    );
    assert_eq!(status, Status::Ok, "{}", body);
}

fn obs_para(client: &Client, body: Value) -> (Status, Value) {
    post_json(client, &format!("/api/video/obs-para/{}", FR_OBS), body)
}

fn obs_story(client: &Client, body: Value) -> (Status, Value) {
    post_json(client, &format!("/api/video/obs-story/{}", FR_OBS), body)
}

/// A client on a working dir with the fr_obs repo and, optionally, the OBS images repo.
/// Absolute dirs are used as in production.
fn obs_client(with_images: bool) -> Client {
    let mut conf = make_test_conf();
    let working_dir = absolute("./test_data/working").unwrap();
    conf["working_dir"] = json!(working_dir);
    conf["repo_dir"] = json!(working_dir);
    let client = Client::tracked(my_rocket(conf)).unwrap();
    copy_repo("fr_obs", "_local_/_local_");
    if with_images {
        copy_repo("obs_images_360", "git.door43.org/uW");
    }
    client
}

fn video_path(name: &str) -> String {
    format!("{}/ingredients/video_content/{}", working_repo_path(FR_OBS), name)
}

fn looks_like_mp4(path: &str) -> bool {
    let bytes = fs::read(path).unwrap_or_default();
    bytes.len() > 1000 && &bytes[4..8] == b"ftyp"
}

#[test]
#[serial]
fn obs_para_builds_video_from_compiled_audio_and_image() {
    require_ffmpeg!();
    let client = obs_client(true);
    compile(&client, 1);
    let (status, body) = obs_para(&client, json!({"story_n": 1, "para_n": 1}));
    assert_eq!(status, Status::Ok, "{}", body);
    assert_eq!(body["is_good"], true);
    assert!(looks_like_mp4(&video_path("obs-para-01-01.mp4")));
    assert!(!Path::new(&video_path("obs-para-01-02.mp4")).exists());
}

#[test]
#[serial]
fn obs_para_accepts_audio_path_override() {
    require_ffmpeg!();
    let client = obs_client(true);
    compile(&client, 1);
    // Paragraph 2 gets the audio of paragraph 1
    let (status, body) = obs_para(
        &client,
        json!({"story_n": 1, "para_n": 2, "audio_path": "audio_content/01-01/01-01.mp3"}),
    );
    assert_eq!(status, Status::Ok, "{}", body);
    assert!(looks_like_mp4(&video_path("obs-para-01-02.mp4")));
}

#[test]
#[serial]
fn obs_para_reports_missing_audio() {
    require_ffmpeg!();
    let client = obs_client(true);
    let (status, body) = obs_para(&client, json!({"story_n": 1, "para_n": 1}));
    assert_eq!(status, Status::NotFound);
    assert_eq!(body["is_good"], false);
    assert_eq!(body["reason_key"], "audio_file_not_found");
}

#[test]
#[serial]
fn obs_para_reports_missing_image() {
    require_ffmpeg!();
    let client = obs_client(false);
    compile(&client, 1);
    let (status, body) = obs_para(&client, json!({"story_n": 1, "para_n": 1}));
    assert_eq!(status, Status::NotFound);
    assert_eq!(body["reason_key"], "image_file_not_found");
    assert!(!Path::new(&video_path("obs-para-01-01.mp4")).exists());
}

#[test]
#[serial]
fn obs_para_reports_missing_repo() {
    require_ffmpeg!();
    let client = make_client();
    let (status, body) = post_json(
        &client,
        "/api/video/obs-para/_local_/_local_/no_such_repo",
        json!({"story_n": 1, "para_n": 1}),
    );
    assert_eq!(status, Status::NotFound);
    assert_eq!(body["is_good"], false);
}

#[test]
#[serial]
fn obs_story_joins_paragraph_videos() {
    require_ffmpeg!();
    let client = obs_client(true);
    for paragraph in [1, 2] {
        compile(&client, paragraph);
        let (status, body) = obs_para(&client, json!({"story_n": 1, "para_n": paragraph}));
        assert_eq!(status, Status::Ok, "{}", body);
    }
    let (status, body) = obs_story(&client, json!({"story_n": 1}));
    assert_eq!(status, Status::Ok, "{}", body);
    assert_eq!(body["is_good"], true);
    assert!(looks_like_mp4(&video_path("obs-story-1.mp4")));

    // The story is both paragraphs, so it is bigger than either of them
    let size = |name: &str| fs::metadata(video_path(name)).unwrap().len();
    assert!(size("obs-story-1.mp4") > size("obs-para-01-01.mp4"));
    assert!(size("obs-story-1.mp4") > size("obs-para-01-02.mp4"));
}

#[test]
#[serial]
fn obs_story_reports_missing_repo() {
    require_ffmpeg!();
    let client = make_client();
    let (status, body) = post_json(
        &client,
        "/api/video/obs-story/_local_/_local_/no_such_repo",
        json!({"story_n": 1}),
    );
    assert_eq!(status, Status::NotFound);
    assert_eq!(body["is_good"], false);
}

#[test]
#[serial]
fn obs_story_reports_missing_video_content() {
    require_ffmpeg!();
    let client = obs_client(true);
    let (status, body) = obs_story(&client, json!({"story_n": 1}));
    assert_eq!(status, Status::NotFound);
    assert_eq!(body["is_good"], false);
    assert_eq!(body["reason_key"], "video_content_not_found");
}

#[test]
#[serial]
fn obs_story_reports_failure_when_no_video_is_created() {
    require_ffmpeg!();
    let client = obs_client(true);
    // No paragraph videos, so there is nothing to join
    fs::create_dir_all(video_path("")).unwrap();
    let (status, body) = obs_story(&client, json!({"story_n": 1}));
    assert_eq!(status, Status::InternalServerError);
    assert_eq!(body["is_good"], false);
    assert_eq!(body["reason_key"], "video_create_error");
    assert!(!Path::new(&video_path("obs-story-1.mp4")).exists());
}

#[test]
#[serial]
fn obs_story_joins_a_range_of_paragraphs() {
    require_ffmpeg!();
    let client = obs_client(true);
    for paragraph in [1, 2] {
        compile(&client, paragraph);
        let (status, body) = obs_para(&client, json!({"story_n": 1, "para_n": paragraph}));
        assert_eq!(status, Status::Ok, "{}", body);
    }
    let size = |name: &str| fs::metadata(video_path(name)).unwrap().len();
    let mut sizes = Vec::new();
    for range in [json!({"from_para_n": 1, "to_para_n": 1}), json!({"from_para_n": 2}), json!({})] {
        let mut form = range.clone();
        form["story_n"] = json!(1);
        fs::remove_file(video_path("obs-story-1.mp4")).ok();
        let (status, body) = obs_story(&client, form);
        assert_eq!(status, Status::Ok, "{}: {}", range, body);
        assert!(looks_like_mp4(&video_path("obs-story-1.mp4")), "{}", range);
        sizes.push(size("obs-story-1.mp4"));
    }
    // Paragraph 1 only, paragraph 2 only and both paragraphs
    assert!(sizes[2] > sizes[0] && sizes[2] > sizes[1], "{:?}", sizes);
}
