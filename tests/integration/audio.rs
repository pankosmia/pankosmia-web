use crate::common::{json_body, make_client};

use rocket::http::Status;
use rocket::local::blocking::Client;
use serde_json::Value;
use serial_test::serial;
use std::fs;
use std::path::{absolute, PathBuf};

/// The desktop app keeps ffmpeg in `_assets/ffmpeg`, next to the working dir.
/// This is outside the purged working dir, so it is removed on drop.
struct BundledFfmpegDir(PathBuf);

impl BundledFfmpegDir {
    fn new() -> Self {
        let dir = absolute("./test_data/_assets/ffmpeg").unwrap();
        let _ = fs::remove_dir_all(&dir);
        BundledFfmpegDir(dir)
    }

    /// Creates a stub file, with parent dirs, relative to the ffmpeg dir
    fn add_file(&self, relative_path: &str) -> PathBuf {
        let path = self.0.join(relative_path);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(&path, b"stub").unwrap();
        path
    }
}

impl Drop for BundledFfmpegDir {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(self.0.parent().unwrap());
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
    fs::create_dir_all(bundled.0.join("ffmpeg")).unwrap();
    let client = make_client();
    assert_eq!(ffmpeg_path(&client), Value::Null);
}
