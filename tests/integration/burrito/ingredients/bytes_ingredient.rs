use crate::common::{
    FR_PSLE, bak_checksum, checksum, copy_repo, disk_checksum, get_bytes, make_client, post_bytes,
    source_file,
};

use rocket::http::{ContentType, Status};
use serial_test::serial;

const FILES: [(&str, &str, &str); 2] = [
    // (v1, v2, ipath)
    ("test_file_v1.txt", "test_file_v2.txt", "files/test_file.txt"),
    ("test_audio_v1.mp3", "test_audio_v2.mp3", "files/test_audio.mp3"),
];

#[test]
#[serial]
fn source_files_have_expected_checksums() {
    assert_eq!(checksum(&source_file("test_file_v1.txt")), "f0373e8cb77cb28d1f66be5fb99e78f1");
    assert_eq!(checksum(&source_file("test_file_v2.txt")), "559a090b58912102374091437457310d");
    assert_eq!(checksum(&source_file("test_audio_v1.mp3")), "207eeda2bc300089518292b3426fc13e");
    assert_eq!(checksum(&source_file("test_audio_v2.mp3")), "f01b99c8b352d244e2ca1a2fb769ba8b");
}

#[test]
#[serial]
fn get_bytes_ingredient() {
    let client = make_client();

    // No repo
    let (status, _, _) = get_bytes(&client, FR_PSLE, "3JN.usfm");
    assert_eq!(status, Status::BadRequest);

    copy_repo("fr_psle", "_local_/_local_");

    // Existing text ingredient, content type from suffix
    let (status, content_type, body) = get_bytes(&client, FR_PSLE, "3JN.usfm");
    assert_eq!(status, Status::Ok);
    assert!(content_type.expect("content type").is_text());
    assert!(body.starts_with(b"\\id 3JN"));

    // Missing ingredient
    let (status, content_type, _) = get_bytes(&client, FR_PSLE, "nothing_here.mp3");
    assert_eq!(status, Status::BadRequest);
    assert_eq!(content_type, Some(ContentType::JSON));

    // Bad ipath
    let (status, _, _) = get_bytes(&client, FR_PSLE, "../metadata.json");
    assert_eq!(status, Status::BadRequest);
}

#[test]
#[serial]
fn post_bytes_ingredient_round_trip() {
    let client = make_client();

    // No repo
    let response = post_bytes(&client, FR_PSLE, "files/test_file.txt", &source_file("test_file_v1.txt"));
    assert_eq!(response.status(), Status::BadRequest);

    copy_repo("fr_psle", "_local_/_local_");

    for (v1, _, ipath) in FILES {
        let bytes = source_file(v1);
        // Subdirectory is created, file is written
        let response = post_bytes(&client, FR_PSLE, ipath, &bytes);
        assert_eq!(response.status(), Status::Ok);
        assert_eq!(disk_checksum(FR_PSLE, ipath), Some(checksum(&bytes)));
        // and is read back unchanged
        let (status, content_type, body) = get_bytes(&client, FR_PSLE, ipath);
        assert_eq!(status, Status::Ok);
        assert_eq!(checksum(&body), checksum(&bytes));
        let expected_type = if ipath.ends_with(".mp3") { ContentType::MP3 } else { ContentType::Plain };
        assert_eq!(content_type, Some(expected_type));
        // No existing file, so no backup
        assert_eq!(bak_checksum(FR_PSLE, ipath), None);
    }
}

#[test]
#[serial]
fn post_bytes_ingredient_makes_bak_of_previous_version() {
    let client = make_client();
    copy_repo("fr_psle", "_local_/_local_");

    for (v1, v2, ipath) in FILES {
        let (v1, v2) = (source_file(v1), source_file(v2));
        assert_eq!(post_bytes(&client, FR_PSLE, ipath, &v1).status(), Status::Ok);
        assert_eq!(post_bytes(&client, FR_PSLE, ipath, &v2).status(), Status::Ok);
        assert_eq!(disk_checksum(FR_PSLE, ipath), Some(checksum(&v2)));
        assert_eq!(bak_checksum(FR_PSLE, ipath), Some(checksum(&v1)));

        // A further write replaces the old backup with the latest previous version
        assert_eq!(post_bytes(&client, FR_PSLE, ipath, &v1).status(), Status::Ok);
        assert_eq!(disk_checksum(FR_PSLE, ipath), Some(checksum(&v1)));
        assert_eq!(bak_checksum(FR_PSLE, ipath), Some(checksum(&v2)));
    }
}
