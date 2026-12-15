use crate::common::{copy_repo, make_client};
use rocket::http::{ContentType, Status};
use serde::Serialize;
use serde_json::to_string;
use serial_test::serial;

#[derive(Serialize)]
pub struct NewScriptureBookForm {
    pub book_code: String,
    pub book_title: String,
    pub book_abbr: String,
    pub add_cv: bool,
    pub vrs_name: Option<String>,
}

fn book_form(book_code: &str, book_title: &str, book_abbr: &str, add_cv: bool) -> String {
    to_string(&NewScriptureBookForm {
        book_code: book_code.to_string(),
        book_title: book_title.to_string(),
        book_abbr: book_abbr.to_string(),
        add_cv,
        vrs_name: None,
    })
    .expect("NewScriptureBookForm as string")
}

#[test]
#[serial]
fn new_scripture_book() {
    let client = make_client();
    copy_repo("fr_psle", "_local_/_local_");

    // Book without chapter and verse stubs
    let mut response = client
        .post("/api/git/new-scripture-book/_local_/_local_/fr_psle")
        .header(ContentType::JSON)
        .body(book_form("GEN", "Genèse", "Gn", false))
        .dispatch();
    assert_eq!(response.status(), Status::Ok);
    response = client
        .get("/api/burrito/ingredient/raw/_local_/_local_/fr_psle?ipath=GEN.usfm")
        .dispatch();
    assert_eq!(response.status(), Status::Ok);
    let usfm = response.into_string().expect("GEN usfm as string");
    assert!(usfm.starts_with("\\id GEN"));
    assert!(usfm.starts_with("\\id GEN fr_psle"));
    assert!(!usfm.contains("\\c 2"));

    // Book with chapter and verse stubs from the repo versification
    response = client
        .post("/api/git/new-scripture-book/_local_/_local_/fr_psle")
        .header(ContentType::JSON)
        .body(book_form("EXO", "Exode", "Ex", true))
        .dispatch();
    assert_eq!(response.status(), Status::Ok);
    response = client
        .get("/api/burrito/ingredient/raw/_local_/_local_/fr_psle?ipath=EXO.usfm")
        .dispatch();
    assert_eq!(response.status(), Status::Ok);
    let usfm = response.into_string().expect("EXO usfm as string");
    assert!(usfm.starts_with("\\id EXO"));
    assert!(usfm.contains("\\c 40"));

    // The new books are in the metadata
    response = client
        .get("/api/burrito/metadata/raw/_local_/_local_/fr_psle")
        .dispatch();
    assert_eq!(response.status(), Status::Ok);
    let metadata = response.into_string().expect("metadata as string");
    assert!(metadata.contains("ingredients/GEN.usfm"));
    assert!(metadata.contains("ingredients/EXO.usfm"));

    // A book already in the metadata is refused
    response = client
        .post("/api/git/new-scripture-book/_local_/_local_/fr_psle")
        .header(ContentType::JSON)
        .body(book_form("EXO", "Exode", "Ex", false))
        .dispatch();
    assert_eq!(response.status(), Status::BadRequest);
}
