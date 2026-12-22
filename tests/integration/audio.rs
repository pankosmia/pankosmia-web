use crate::common::{copy_repo, json_body, make_client, make_test_conf, require_ffmpeg, working_repo_path, FR_OBS};

use pankosmia_web::rocket as my_rocket;
use rocket::http::{ContentType, Status};
use rocket::local::blocking::Client;
use serde_json::{json, Value};
use serial_test::serial;
use std::fs;
use std::path::{absolute, Path, PathBuf};

/// The desktop app keeps ffmpeg in `_assets/ffmpeg`, next to the working dir.
/// `_assets` is outside the purged working dir, so it is removed on drop.
struct BundledFfmpegDir {
    assets_dir: PathBuf,
}

impl BundledFfmpegDir {
    fn new() -> Self {
        let assets_dir = absolute("./test_data/_assets").unwrap();
        let bundled = BundledFfmpegDir { assets_dir };
        bundled.remove_assets_dir();
        bundled
    }

    fn ffmpeg_dir(&self) -> PathBuf {
        self.assets_dir.join("ffmpeg")
    }

    /// Creates a stub file, with parent dirs, relative to the ffmpeg dir
    fn add_file(&self, relative_path: &str) -> PathBuf {
        let path = self.ffmpeg_dir().join(relative_path);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(&path, b"stub").unwrap();
        path
    }

    /// Recursively deletes the assets dir, but only if it is exactly
    /// `<cwd>/test_data/_assets` and is a real directory, not a symlink
    fn remove_assets_dir(&self) {
        let expected = std::env::current_dir()
            .unwrap()
            .join("test_data")
            .join("_assets");
        assert_eq!(self.assets_dir, expected, "refusing to delete unexpected path");
        match fs::symlink_metadata(&self.assets_dir) {
            Ok(meta) => {
                assert!(
                    meta.is_dir() && !meta.file_type().is_symlink(),
                    "refusing to delete {:?}: not a plain directory",
                    self.assets_dir
                );
                fs::remove_dir_all(&self.assets_dir).unwrap();
            }
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => {}
            Err(e) => panic!("could not inspect {:?}: {}", self.assets_dir, e),
        }
    }
}

impl Drop for BundledFfmpegDir {
    fn drop(&mut self) {
        // Avoid a second panic (abort) if the safety check fails while unwinding
        if !std::thread::panicking() {
            self.remove_assets_dir();
        }
    }
}

fn ffmpeg_path(client: &Client) -> Value {
    let response = client.get("/api/audio/ffmpeg-path").dispatch();
    assert_eq!(response.status(), Status::Ok);
    let body = json_body(response);
    assert_eq!(body["is_good"], true);
    body["payload"]["path"].clone()
}

#[test]
#[serial]
fn ffmpeg_path_is_null_when_no_bundled_ffmpeg() {
    let _bundled = BundledFfmpegDir::new();
    let client = make_client();
    assert_eq!(ffmpeg_path(&client), Value::Null);
}

#[test]
#[serial]
fn ffmpeg_path_finds_bundled_ffmpeg_in_nested_dir() {
    let bundled = BundledFfmpegDir::new();
    let expected = bundled.add_file("7.1.1/bin/ffmpeg");
    let client = make_client();
    // The path is relative to the cwd here because the test config's working_dir is relative
    let found = ffmpeg_path(&client);
    assert_eq!(absolute(found.as_str().expect("path as str")).unwrap(), expected);
}

#[test]
#[serial]
fn ffmpeg_path_ignores_other_files_and_directories() {
    let bundled = BundledFfmpegDir::new();
    bundled.add_file("7.1.1/bin/ffprobe");
    bundled.add_file("7.1.1/ffmpeg.txt");
    fs::create_dir_all(bundled.ffmpeg_dir()).unwrap();
    let client = make_client();
    assert_eq!(ffmpeg_path(&client), Value::Null);
}

// Compilation tests. These need ffmpeg on the PATH and are skipped without it.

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

fn compile(client: &Client, repo: &str, body: Value) -> (Status, Value) {
    post_json(client, &format!("/api/audio/compile/{}", repo), body)
}

fn compile_chapter(client: &Client, repo: &str, body: Value) -> (Status, Value) {
    post_json(client, &format!("/api/audio/compile-chapter/{}", repo), body)
}

/// A client with absolute working and repo dirs, as in production. ffmpeg's concat demuxer
/// resolves relative paths against the list file, so the chapter tests need absolute paths.
fn obs_client() -> Client {
    let mut conf = make_test_conf();
    let working_dir = absolute("./test_data/working").unwrap();
    conf["working_dir"] = json!(working_dir);
    conf["repo_dir"] = json!(working_dir);
    let client = Client::tracked(my_rocket(conf)).unwrap();
    copy_repo("fr_obs", "_local_/_local_");
    client
}

fn audio_content_path(relative: &str) -> String {
    format!("{}/ingredients/audio_content/{}", working_repo_path(FR_OBS), relative)
}

fn looks_like_mp3(path: &str) -> bool {
    let bytes = fs::read(path).unwrap_or_default();
    bytes.len() > 1000
        && (bytes.starts_with(b"ID3") || (bytes[0] == 0xFF && bytes[1] & 0xE0 == 0xE0))
}

#[test]
#[serial]
fn compile_renders_paragraph_mp3() {
    require_ffmpeg!();
    let client = obs_client();
    assert!(!Path::new(&audio_content_path("01-01/01-01.mp3")).exists());
    let (status, body) = compile(&client, FR_OBS, json!({"chapter": 1, "paragraph": 1}));
    assert_eq!(status, Status::Ok, "{}", body);
    assert_eq!(body["is_good"], true);
    assert!(looks_like_mp3(&audio_content_path("01-01/01-01.mp3")));
}

#[test]
#[serial]
fn compile_reports_missing_project() {
    require_ffmpeg!();
    let client = obs_client();
    let (status, body) = compile(&client, FR_OBS, json!({"chapter": 1, "paragraph": 9}));
    assert_eq!(status, Status::NotFound);
    assert_eq!(body["is_good"], false);
}

#[test]
#[serial]
fn compile_reports_missing_repo() {
    require_ffmpeg!();
    let client = make_client();
    let (status, body) = compile(&client, "_local_/_local_/no_such_repo", json!({"chapter": 1, "paragraph": 1}));
    assert_eq!(status, Status::NotFound);
    assert_eq!(body["is_good"], false);
}

#[test]
#[serial]
fn compile_rejects_bad_projects() {
    require_ffmpeg!();
    let client = obs_client();
    let project = audio_content_path("01-01/01-01_project.json");
    let cases = [
        ("not json", Status::BadRequest),
        ("{}", Status::BadRequest),
        (r#"{"tracks": []}"#, Status::BadRequest),
        (r#"{"tracks": [{"edl": []}]}"#, Status::BadRequest),
        (r#"{"tracks": [{"id": "x"}]}"#, Status::BadRequest),
        // The EDL has a segment, but its audio buffer does not exist
        (
            r#"{"tracks": [{"id": "missing", "edl": [{"vStart": 0, "srcStart": 0, "srcEnd": 1, "bufferTrackId": null}]}]}"#,
            Status::BadRequest,
        ),
    ];
    for (content, expected) in cases {
        fs::write(&project, content).unwrap();
        let (status, body) = compile(&client, FR_OBS, json!({"chapter": 1, "paragraph": 1}));
        assert_eq!(status, expected, "{}: {}", content, body);
        assert_eq!(body["is_good"], false, "{}", content);
    }
    assert!(!Path::new(&audio_content_path("01-01/01-01.mp3")).exists());
}

#[test]
#[serial]
fn compile_chapter_joins_paragraph_mp3s() {
    require_ffmpeg!();
    let client = obs_client();
    for paragraph in [1, 2] {
        let (status, body) = compile(&client, FR_OBS, json!({"chapter": 1, "paragraph": paragraph}));
        assert_eq!(status, Status::Ok, "{}", body);
    }
    let (status, body) = compile_chapter(&client, FR_OBS, json!({"chapter": 1}));
    assert_eq!(status, Status::Ok, "{}", body);
    assert_eq!(body["is_good"], true);

    let chapter = audio_content_path("01.mp3");
    assert!(looks_like_mp3(&chapter));
    // The chapter is a stream copy of the paragraphs, so it is about as big as both together
    let size = |p: &str| fs::metadata(audio_content_path(p)).unwrap().len() as f64;
    let expected = size("01-01/01-01.mp3") + size("01-02/01-02.mp3");
    assert!((size("01.mp3") - expected).abs() < expected * 0.05, "chapter size {}", size("01.mp3"));
}

#[test]
#[serial]
fn compile_chapter_needs_paragraph_mp3s() {
    require_ffmpeg!();
    let client = obs_client();
    let (status, body) = compile_chapter(&client, FR_OBS, json!({"chapter": 1}));
    assert_eq!(status, Status::BadRequest);
    assert_eq!(body["is_good"], false);
    // Chapter 2 has no paragraphs at all
    let (status, _) = compile_chapter(&client, FR_OBS, json!({"chapter": 2}));
    assert_eq!(status, Status::BadRequest);
}

#[test]
#[serial]
fn compile_chapter_reports_missing_audio_content_and_repo() {
    require_ffmpeg!();
    let client = obs_client();
    fs::remove_dir_all(audio_content_path("")).unwrap();
    let (status, _) = compile_chapter(&client, FR_OBS, json!({"chapter": 1}));
    assert_eq!(status, Status::NotFound);
    let (status, _) = compile_chapter(&client, "_local_/_local_/no_such_repo", json!({"chapter": 1}));
    assert_eq!(status, Status::NotFound);
}
