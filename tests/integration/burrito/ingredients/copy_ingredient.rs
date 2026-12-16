use crate::common::{
    FR_PSLE, bak_checksum, checksum, copy_repo, disk_checksum, make_client, post_bytes, post_empty,
    source_file,
};

use rocket::http::Status;
use serial_test::serial;

fn copy_url(src: &str, target: &str, options: &str) -> String {
    format!(
        "/api/burrito/ingredient/copy/{}?src_path={}&target_path={}{}",
        FR_PSLE, src, target, options
    )
}

#[test]
#[serial]
fn copy_ingredient_preserves_content() {
    let client = make_client();
    copy_repo("fr_psle", "_local_/_local_");

    for (name, src, target) in [
        ("test_file_v1.txt", "files/a.txt", "copies/deeper/b.txt"),
        ("test_audio_v1.mp3", "files/a.mp3", "copies/deeper/b.mp3"),
    ] {
        let bytes = source_file(name);
        assert_eq!(post_bytes(&client, FR_PSLE, src, &bytes).status(), Status::Ok);
        let response = post_empty(&client, copy_url(src, target, ""));
        assert_eq!(response.status(), Status::Ok);
        // Both exist, identical, no bak files
        assert_eq!(disk_checksum(FR_PSLE, src), Some(checksum(&bytes)));
        assert_eq!(disk_checksum(FR_PSLE, target), Some(checksum(&bytes)));
        assert_eq!(bak_checksum(FR_PSLE, src), None);
        assert_eq!(bak_checksum(FR_PSLE, target), None);
    }
}

#[test]
#[serial]
fn copy_ingredient_delete_src() {
    let client = make_client();
    copy_repo("fr_psle", "_local_/_local_");
    let bytes = source_file("test_audio_v1.mp3");
    assert_eq!(post_bytes(&client, FR_PSLE, "files/a.mp3", &bytes).status(), Status::Ok);

    assert_eq!(
        post_empty(&client, copy_url("files/a.mp3", "files/b.mp3", "&delete_src=true")).status(),
        Status::Ok
    );
    assert_eq!(disk_checksum(FR_PSLE, "files/a.mp3"), None);
    assert_eq!(disk_checksum(FR_PSLE, "files/b.mp3"), Some(checksum(&bytes)));
    // The source is removed outright, without a bak file
    assert_eq!(bak_checksum(FR_PSLE, "files/a.mp3"), None);

    // delete_src=false keeps the source
    assert_eq!(
        post_empty(&client, copy_url("files/b.mp3", "files/c.mp3", "&delete_src=false")).status(),
        Status::Ok
    );
    assert_eq!(disk_checksum(FR_PSLE, "files/b.mp3"), Some(checksum(&bytes)));
    assert_eq!(disk_checksum(FR_PSLE, "files/c.mp3"), Some(checksum(&bytes)));
}

#[test]
#[serial]
fn copy_ingredient_over_existing_makes_bak() {
    let client = make_client();
    copy_repo("fr_psle", "_local_/_local_");
    let (v1, v2) = (source_file("test_file_v1.txt"), source_file("test_file_v2.txt"));
    assert_eq!(post_bytes(&client, FR_PSLE, "files/src.txt", &v2).status(), Status::Ok);
    assert_eq!(post_bytes(&client, FR_PSLE, "files/target.txt", &v1).status(), Status::Ok);

    assert_eq!(
        post_empty(&client, copy_url("files/src.txt", "files/target.txt", "")).status(),
        Status::Ok
    );
    assert_eq!(disk_checksum(FR_PSLE, "files/target.txt"), Some(checksum(&v2)));
    assert_eq!(bak_checksum(FR_PSLE, "files/target.txt"), Some(checksum(&v1)));

    // And the copy can be reverted
    let response = post_empty(
        &client,
        format!("/api/burrito/ingredient/revert/{}?ipath=files/target.txt", FR_PSLE),
    );
    assert_eq!(response.status(), Status::Ok);
    assert_eq!(disk_checksum(FR_PSLE, "files/target.txt"), Some(checksum(&v1)));
    assert_eq!(bak_checksum(FR_PSLE, "files/target.txt"), None);
}

#[test]
#[serial]
fn copy_ingredient_errors() {
    let client = make_client();

    // No repo
    assert_eq!(
        post_empty(&client, copy_url("3JN.usfm", "copy.usfm", "")).status(),
        Status::BadRequest
    );

    copy_repo("fr_psle", "_local_/_local_");
    let before = disk_checksum(FR_PSLE, "3JN.usfm");
    // Missing source
    assert_eq!(
        post_empty(&client, copy_url("nothing.usfm", "copy.usfm", "")).status(),
        Status::BadRequest
    );
    // Source and target identical
    assert_eq!(
        post_empty(&client, copy_url("3JN.usfm", "3JN.usfm", "&delete_src=true")).status(),
        Status::BadRequest
    );
    assert_eq!(disk_checksum(FR_PSLE, "3JN.usfm"), before);
    assert_eq!(bak_checksum(FR_PSLE, "3JN.usfm"), None);
    // Bad paths
    assert_eq!(
        post_empty(&client, copy_url("3JN.usfm", "../copy.usfm", "")).status(),
        Status::BadRequest
    );
}
