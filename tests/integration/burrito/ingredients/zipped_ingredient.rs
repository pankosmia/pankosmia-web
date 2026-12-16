use crate::common::{
    FR_PSLE, make_zip, bak_md5_on_disk, md5_hex, copy_repo, ingredient_md5_on_disk, json_body, make_client,
    post_ingredient_bytes, post_ingredient_revert, post_ingredients_delete_dir, post_multipart_file, read_test_file, working_ingredient_path,
};

use rocket::http::{ContentType, Status};
use rocket::local::blocking::{Client, LocalResponse};
use serial_test::serial;
use std::collections::BTreeMap;
use std::io::{Cursor, Read};
use std::path::Path;
use zip::ZipArchive;

fn get_zipped<'c>(client: &'c Client, repo_path: &str, ipath: &str) -> LocalResponse<'c> {
    client
        .get(format!(
            "/api/burrito/ingredient/zipped/{}?ipath={}",
            repo_path, ipath
        ))
        .dispatch()
}

fn post_zipped<'c>(client: &'c Client, repo_path: &str, ipath: &str, zip: &[u8]) -> LocalResponse<'c> {
    post_multipart_file(
        client,
        format!("/api/burrito/ingredient/zipped/{}?ipath={}", repo_path, ipath),
        zip,
    )
}

/// Checksums of the files in a zip, by name
fn zip_checksums(zip: Vec<u8>) -> BTreeMap<String, String> {
    let mut archive = ZipArchive::new(Cursor::new(zip)).expect("zip archive");
    let mut checksums = BTreeMap::new();
    for i in 0..archive.len() {
        let mut file = archive.by_index(i).unwrap();
        let name = file.name().unwrap().to_string();
        if file.is_file() {
            let mut bytes = Vec::new();
            file.read_to_end(&mut bytes).unwrap();
            checksums.insert(name, md5_hex(&bytes));
        }
    }
    checksums
}

#[test]
#[serial]
fn get_zipped_ingredients() {
    let client = make_client();

    // No repo
    assert_eq!(get_zipped(&client, FR_PSLE, "media").status(), Status::BadRequest);

    copy_repo("fr_psle", "_local_/_local_");
    let (txt, mp3) = (read_test_file("test_file_v1.txt"), read_test_file("test_audio_v1.mp3"));
    assert_eq!(post_ingredient_bytes(&client, FR_PSLE, "media/test_file.txt", &txt).status(), Status::Ok);
    assert_eq!(post_ingredient_bytes(&client, FR_PSLE, "media/sub/test_audio.mp3", &mp3).status(), Status::Ok);

    let response = get_zipped(&client, FR_PSLE, "media");
    assert_eq!(response.status(), Status::Ok);
    assert_eq!(response.content_type(), Some(ContentType::ZIP));
    let zipped = zip_checksums(response.into_bytes().expect("zip bytes"));
    assert_eq!(
        zipped,
        BTreeMap::from([
            ("test_file.txt".to_string(), md5_hex(&txt)),
            ("sub/test_audio.mp3".to_string(), md5_hex(&mp3)),
        ])
    );

    // Whole ingredients dir
    let zipped = zip_checksums(get_zipped(&client, FR_PSLE, "").into_bytes().unwrap());
    assert!(zipped.contains_key("3JN.usfm"));
    assert!(zipped.contains_key("media/sub/test_audio.mp3"));

    // Missing dir; a file is not a dir; bad path
    let response = get_zipped(&client, FR_PSLE, "nothing");
    assert_eq!(response.status(), Status::BadRequest);
    assert_eq!(response.content_type(), Some(ContentType::JSON));
    assert_eq!(get_zipped(&client, FR_PSLE, "media/test_file.txt").status(), Status::BadRequest);
    assert_eq!(get_zipped(&client, FR_PSLE, "../media").status(), Status::BadRequest);
}

#[test]
#[serial]
fn get_zipped_ingredients_excludes_bak_files() {
    let client = make_client();
    copy_repo("fr_psle", "_local_/_local_");
    let (v1, v2) = (read_test_file("test_file_v1.txt"), read_test_file("test_file_v2.txt"));
    assert_eq!(post_ingredient_bytes(&client, FR_PSLE, "media/test_file.txt", &v1).status(), Status::Ok);
    assert_eq!(post_ingredient_bytes(&client, FR_PSLE, "media/test_file.txt", &v2).status(), Status::Ok);

    let zipped = zip_checksums(get_zipped(&client, FR_PSLE, "media").into_bytes().unwrap());
    assert_eq!(
        zipped,
        BTreeMap::from([("test_file.txt".to_string(), md5_hex(&v2))])
    );
    assert_eq!(bak_md5_on_disk(FR_PSLE, "media/test_file.txt"), Some(md5_hex(&v1)));
}

#[test]
#[serial]
fn post_zipped_ingredients() {
    let client = make_client();
    let (txt, mp3) = (read_test_file("test_file_v1.txt"), read_test_file("test_audio_v1.mp3"));
    let zip = make_zip(&[("test_file.txt", &txt), ("sub/test_audio.mp3", &mp3)]);

    // No repo
    assert_eq!(post_zipped(&client, FR_PSLE, "imports", &zip).status(), Status::BadRequest);

    copy_repo("fr_psle", "_local_/_local_");
    assert_eq!(post_zipped(&client, FR_PSLE, "imports", &zip).status(), Status::Ok);
    assert_eq!(ingredient_md5_on_disk(FR_PSLE, "imports/test_file.txt"), Some(md5_hex(&txt)));
    assert_eq!(ingredient_md5_on_disk(FR_PSLE, "imports/sub/test_audio.mp3"), Some(md5_hex(&mp3)));
    assert_eq!(bak_md5_on_disk(FR_PSLE, "imports/test_file.txt"), None);

    // Not a zip
    let response = post_zipped(&client, FR_PSLE, "imports", b"not a zip");
    assert_eq!(response.status(), Status::InternalServerError);
    assert_eq!(json_body(response)["reason_key"], "zip_unpack_error");
    // Bad path
    assert_eq!(post_zipped(&client, FR_PSLE, "../imports", &zip).status(), Status::BadRequest);
}

#[test]
#[serial]
fn post_zipped_ingredients_makes_bak_of_previous_version() {
    let client = make_client();
    copy_repo("fr_psle", "_local_/_local_");
    let (v1, v2) = (read_test_file("test_file_v1.txt"), read_test_file("test_file_v2.txt"));
    let (a1, a2) = (read_test_file("test_audio_v1.mp3"), read_test_file("test_audio_v2.mp3"));
    let zip1 = make_zip(&[("test_file.txt", &v1), ("sub/test_audio.mp3", &a1)]);
    let zip2 = make_zip(&[("test_file.txt", &v2), ("sub/test_audio.mp3", &a2)]);
    assert_eq!(post_zipped(&client, FR_PSLE, "imports", &zip1).status(), Status::Ok);
    assert_eq!(post_zipped(&client, FR_PSLE, "imports", &zip2).status(), Status::Ok);
    assert_eq!(ingredient_md5_on_disk(FR_PSLE, "imports/test_file.txt"), Some(md5_hex(&v2)));
    assert_eq!(bak_md5_on_disk(FR_PSLE, "imports/test_file.txt"), Some(md5_hex(&v1)));
    assert_eq!(ingredient_md5_on_disk(FR_PSLE, "imports/sub/test_audio.mp3"), Some(md5_hex(&a2)));
    assert_eq!(bak_md5_on_disk(FR_PSLE, "imports/sub/test_audio.mp3"), Some(md5_hex(&a1)));

    // Revert restores the previous version
    let response = post_ingredient_revert(&client, FR_PSLE, "imports/test_file.txt");
    assert_eq!(response.status(), Status::Ok);
    assert_eq!(ingredient_md5_on_disk(FR_PSLE, "imports/test_file.txt"), Some(md5_hex(&v1)));
}

#[test]
#[serial]
fn zipped_ingredients_round_trip_via_delete_dir() {
    let client = make_client();
    copy_repo("fr_psle", "_local_/_local_");
    let (txt, mp3) = (read_test_file("test_file_v2.txt"), read_test_file("test_audio_v2.mp3"));
    assert_eq!(post_ingredient_bytes(&client, FR_PSLE, "media/test_file.txt", &txt).status(), Status::Ok);
    assert_eq!(post_ingredient_bytes(&client, FR_PSLE, "media/sub/test_audio.mp3", &mp3).status(), Status::Ok);
    let zip = get_zipped(&client, FR_PSLE, "media").into_bytes().unwrap();

    // Delete the dir, then restore it from the zip
    let response = post_ingredients_delete_dir(&client, FR_PSLE, "media");
    assert_eq!(response.status(), Status::Ok);
    assert!(!Path::new(&working_ingredient_path(FR_PSLE, "media")).exists());
    assert_eq!(post_zipped(&client, FR_PSLE, "media", &zip).status(), Status::Ok);
    assert_eq!(ingredient_md5_on_disk(FR_PSLE, "media/test_file.txt"), Some(md5_hex(&txt)));
    assert_eq!(ingredient_md5_on_disk(FR_PSLE, "media/sub/test_audio.mp3"), Some(md5_hex(&mp3)));
}
