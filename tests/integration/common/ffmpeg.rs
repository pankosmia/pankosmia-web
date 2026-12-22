use std::process::{Command, Stdio};

/// True if an ffmpeg executable is on the PATH, as needed by the audio and video endpoints
pub(crate) fn ffmpeg_available() -> bool {
    Command::new("ffmpeg")
        .arg("-version")
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status()
        .map(|s| s.success())
        .unwrap_or(false)
}

/// Returns from the calling test, with a message, if ffmpeg is not installed
macro_rules! require_ffmpeg {
    () => {
        if !$crate::common::ffmpeg_available() {
            eprintln!("SKIPPED: ffmpeg is not installed");
            return;
        }
    };
}
pub(crate) use require_ffmpeg;
