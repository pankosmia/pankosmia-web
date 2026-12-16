use crate::common::{
    FR_PSLE, bak_md5_on_disk, md5_hex, copy_repo, ingredient_md5_on_disk, make_client, post_ingredient_bytes, post_ingredient_revert,
    read_test_file,
};

use rocket::http::Status;
use rocket::local::blocking::{Client, LocalResponse};
use serial_test::serial;

fn post_copy<'c>(client: &'c Client, src: &str, target: &str, options: &str) -> LocalResponse<'c> {
    client
        .post(format!(
            "/api/burrito/ingredient/copy/{}?src_path={}&target_path={}{}",
            FR_PSLE, src, target, options
        ))
        .dispatch()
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
        let bytes = read_test_file(name);
        assert_eq!(post_ingredient_bytes(&client, FR_PSLE, src, &bytes).status(), Status::Ok);
        let response = post_copy(&client, src, target, "");
        assert_eq!(response.status(), Status::Ok);
        // Both exist, identical, no bak files
        assert_eq!(ingredient_md5_on_disk(FR_PSLE, src), Some(md5_hex(&bytes)));
        assert_eq!(ingredient_md5_on_disk(FR_PSLE, target), Some(md5_hex(&bytes)));
        assert_eq!(bak_md5_on_disk(FR_PSLE, src), None);
        assert_eq!(bak_md5_on_disk(FR_PSLE, target), None);
    }
}

#[test]
#[serial]
fn copy_ingredient_delete_src() {
    let client = make_client();
    copy_repo("fr_psle", "_local_/_local_");
    let bytes = read_test_file("test_audio_v1.mp3");
    assert_eq!(post_ingredient_bytes(&client, FR_PSLE, "files/a.mp3", &bytes).status(), Status::Ok);

    assert_eq!(
        post_copy(&client, "files/a.mp3", "files/b.mp3", "&delete_src=true").status(),
        Status::Ok
    );
    assert_eq!(ingredient_md5_on_disk(FR_PSLE, "files/a.mp3"), None);
    assert_eq!(ingredient_md5_on_disk(FR_PSLE, "files/b.mp3"), Some(md5_hex(&bytes)));
    // The source is removed outright, without a bak file
    assert_eq!(bak_md5_on_disk(FR_PSLE, "files/a.mp3"), None);

    // delete_src=false keeps the source
    assert_eq!(
        post_copy(&client, "files/b.mp3", "files/c.mp3", "&delete_src=false").status(),
        Status::Ok
    );
    assert_eq!(ingredient_md5_on_disk(FR_PSLE, "files/b.mp3"), Some(md5_hex(&bytes)));
    assert_eq!(ingredient_md5_on_disk(FR_PSLE, "files/c.mp3"), Some(md5_hex(&bytes)));
}

#[test]
#[serial]
fn copy_ingredient_over_existing_makes_bak() {
    let client = make_client();
    copy_repo("fr_psle", "_local_/_local_");
    let (v1, v2) = (read_test_file("test_file_v1.txt"), read_test_file("test_file_v2.txt"));
    assert_eq!(post_ingredient_bytes(&client, FR_PSLE, "files/src.txt", &v2).status(), Status::Ok);
    assert_eq!(post_ingredient_bytes(&client, FR_PSLE, "files/target.txt", &v1).status(), Status::Ok);

    assert_eq!(
        post_copy(&client, "files/src.txt", "files/target.txt", "").status(),
        Status::Ok
    );
    assert_eq!(ingredient_md5_on_disk(FR_PSLE, "files/target.txt"), Some(md5_hex(&v2)));
    assert_eq!(bak_md5_on_disk(FR_PSLE, "files/target.txt"), Some(md5_hex(&v1)));

    // And the copy can be reverted
    let response = post_ingredient_revert(&client, FR_PSLE, "files/target.txt");
    assert_eq!(response.status(), Status::Ok);
    assert_eq!(ingredient_md5_on_disk(FR_PSLE, "files/target.txt"), Some(md5_hex(&v1)));
    assert_eq!(bak_md5_on_disk(FR_PSLE, "files/target.txt"), None);
}

#[test]
#[serial]
fn copy_ingredient_errors() {
    let client = make_client();

    // No repo
    assert_eq!(
        post_copy(&client, "3JN.usfm", "copy.usfm", "").status(),
        Status::BadRequest
    );

    copy_repo("fr_psle", "_local_/_local_");
    let before = ingredient_md5_on_disk(FR_PSLE, "3JN.usfm");
    // Missing source
    assert_eq!(
        post_copy(&client, "nothing.usfm", "copy.usfm", "").status(),
        Status::BadRequest
    );
    // Source and target identical
    assert_eq!(
        post_copy(&client, "3JN.usfm", "3JN.usfm", "&delete_src=true").status(),
        Status::BadRequest
    );
    assert_eq!(ingredient_md5_on_disk(FR_PSLE, "3JN.usfm"), before);
    assert_eq!(bak_md5_on_disk(FR_PSLE, "3JN.usfm"), None);
    // Bad paths
    assert_eq!(
        post_copy(&client, "3JN.usfm", "../copy.usfm", "").status(),
        Status::BadRequest
    );
}
