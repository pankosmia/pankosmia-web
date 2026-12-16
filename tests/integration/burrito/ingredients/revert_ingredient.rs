use crate::common::{
    FR_PSLE, bak_md5_on_disk, md5_hex, copy_repo, ingredient_md5_on_disk, get_ingredient_bytes, make_client, post_ingredient_bytes,
    post_ingredient_delete, post_ingredient_raw, post_ingredient_revert, read_test_file,
};

use rocket::http::Status;
use serial_test::serial;

#[test]
#[serial]
fn revert_without_bak_fails() {
    let client = make_client();

    // No repo
    assert_eq!(post_ingredient_revert(&client, FR_PSLE, "3JN.usfm").status(), Status::BadRequest);

    copy_repo("fr_psle", "_local_/_local_");
    let before = ingredient_md5_on_disk(FR_PSLE, "3JN.usfm");
    assert_eq!(post_ingredient_revert(&client, FR_PSLE, "3JN.usfm").status(), Status::BadRequest);
    assert_eq!(ingredient_md5_on_disk(FR_PSLE, "3JN.usfm"), before);
}

#[test]
#[serial]
fn revert_bytes_ingredient_restores_previous_version() {
    let client = make_client();
    copy_repo("fr_psle", "_local_/_local_");

    for (v1, v2, ipath) in [
        ("test_file_v1.txt", "test_file_v2.txt", "files/test_file.txt"),
        ("test_audio_v1.mp3", "test_audio_v2.mp3", "files/test_audio.mp3"),
    ] {
        let (v1, v2) = (read_test_file(v1), read_test_file(v2));
        assert_eq!(post_ingredient_bytes(&client, FR_PSLE, ipath, &v1).status(), Status::Ok);
        assert_eq!(post_ingredient_bytes(&client, FR_PSLE, ipath, &v2).status(), Status::Ok);

        // Revert: v1 is back, and the bak file is consumed
        assert_eq!(post_ingredient_revert(&client, FR_PSLE, ipath).status(), Status::Ok);
        let (status, _, body) = get_ingredient_bytes(&client, FR_PSLE, ipath);
        assert_eq!(status, Status::Ok);
        assert_eq!(md5_hex(&body), md5_hex(&v1));
        assert_eq!(bak_md5_on_disk(FR_PSLE, ipath), None);

        // A second revert has nothing to revert to
        assert_eq!(post_ingredient_revert(&client, FR_PSLE, ipath).status(), Status::BadRequest);
        assert_eq!(ingredient_md5_on_disk(FR_PSLE, ipath), Some(md5_hex(&v1)));
    }
}

#[test]
#[serial]
fn bak_files_with_raw_post_and_delete() {
    let client = make_client();
    copy_repo("fr_psle", "_local_/_local_");
    let ipath = "files/test_file.txt";
    let v1 = String::from_utf8(read_test_file("test_file_v1.txt")).unwrap();
    let v2 = String::from_utf8(read_test_file("test_file_v2.txt")).unwrap();
    let (c1, c2) = (md5_hex(v1.as_bytes()), md5_hex(v2.as_bytes()));

    // Default raw post makes a bak file of the previous version
    assert_eq!(post_ingredient_raw(&client, FR_PSLE, ipath, &v1, "").status(), Status::Ok);
    assert_eq!(bak_md5_on_disk(FR_PSLE, ipath), None);
    assert_eq!(post_ingredient_raw(&client, FR_PSLE, ipath, &v2, "").status(), Status::Ok);
    assert_eq!(ingredient_md5_on_disk(FR_PSLE, ipath), Some(c2.clone()));
    assert_eq!(bak_md5_on_disk(FR_PSLE, ipath), Some(c1.clone()));

    // Revert gets v1 back and consumes the bak file
    assert_eq!(post_ingredient_revert(&client, FR_PSLE, ipath).status(), Status::Ok);
    assert_eq!(ingredient_md5_on_disk(FR_PSLE, ipath), Some(c1.clone()));
    assert_eq!(bak_md5_on_disk(FR_PSLE, ipath), None);

    // no_bak raw post overwrites without making a bak file
    assert_eq!(post_ingredient_raw(&client, FR_PSLE, ipath, &v2, "&no_bak").status(), Status::Ok);
    assert_eq!(ingredient_md5_on_disk(FR_PSLE, ipath), Some(c2.clone()));
    assert_eq!(bak_md5_on_disk(FR_PSLE, ipath), None);
    assert_eq!(post_ingredient_revert(&client, FR_PSLE, ipath).status(), Status::BadRequest);

    // Default delete moves the file to a bak file, which can be reverted
    assert_eq!(post_ingredient_delete(&client, FR_PSLE, ipath, "").status(), Status::Ok);
    assert_eq!(ingredient_md5_on_disk(FR_PSLE, ipath), None);
    assert_eq!(bak_md5_on_disk(FR_PSLE, ipath), Some(c2.clone()));
    assert_eq!(post_ingredient_revert(&client, FR_PSLE, ipath).status(), Status::Ok);
    assert_eq!(ingredient_md5_on_disk(FR_PSLE, ipath), Some(c2));
    assert_eq!(bak_md5_on_disk(FR_PSLE, ipath), None);

    // no_bak delete leaves nothing to revert
    assert_eq!(post_ingredient_delete(&client, FR_PSLE, ipath, "&no_bak").status(), Status::Ok);
    assert_eq!(ingredient_md5_on_disk(FR_PSLE, ipath), None);
    assert_eq!(bak_md5_on_disk(FR_PSLE, ipath), None);
    assert_eq!(post_ingredient_revert(&client, FR_PSLE, ipath).status(), Status::BadRequest);

    // Deleting a missing file fails
    assert_eq!(post_ingredient_delete(&client, FR_PSLE, ipath, "").status(), Status::BadRequest);
}
