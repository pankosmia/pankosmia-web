use crate::common::{json_body, make_client, restarted_client};

use rocket::http::{ContentType, Status};
use rocket::local::blocking::Client;
use serde_json::{json, Value};
use serial_test::serial;

fn get_bcv(client: &Client) -> Value {
    let response = client.get("/api/navigation/bcv").dispatch();
    assert_eq!(response.status(), Status::Ok);
    assert_eq!(response.content_type(), Some(ContentType::JSON));
    json_body(response)
}

fn post_status(client: &Client, path: &str) -> Status {
    client.post(format!("/api/navigation/bcv/{}", path)).dispatch().status()
}

#[test]
#[serial]
fn post_bcv_sets_single_verse() {
    let client = make_client();
    let response = client.post("/api/navigation/bcv/JHN/3/16").dispatch();
    assert_eq!(response.status(), Status::Ok);
    assert_eq!(
        get_bcv(&client),
        json!({"book_code": "JHN", "chapter": 3, "verse": 16, "to_verse": 16})
    );
}

#[test]
#[serial]
fn post_bcv_sets_verse_range() {
    let client = make_client();
    let response = client.post("/api/navigation/bcv/1CO/13/4/7").dispatch();
    assert_eq!(response.status(), Status::Ok);
    assert_eq!(
        get_bcv(&client),
        json!({"book_code": "1CO", "chapter": 13, "verse": 4, "to_verse": 7})
    );
}

#[test]
#[serial]
fn post_bcv_replaces_previous_value() {
    let client = make_client();
    client.post("/api/navigation/bcv/GEN/1/1/5").dispatch();
    client.post("/api/navigation/bcv/EXO/2/3").dispatch();
    assert_eq!(
        get_bcv(&client),
        json!({"book_code": "EXO", "chapter": 2, "verse": 3, "to_verse": 3})
    );
}

#[test]
#[serial]
fn post_bcv_rejects_non_positive_or_non_integer_numbers() {
    let client = make_client();
    client.post("/api/navigation/bcv/TIT/1/1").dispatch();
    for path in [
        "JHN/x/16",
        "JHN/3/y",
        "JHN/-3/16",
        "JHN/3/-16",
        "JHN/3.5/16",
        "JHN/3/16/z",
        "JHN/3/16/-1",
        "JHN/3/16/1.5",
    ] {
        assert_ne!(post_status(&client, path), Status::Ok, "POST {}", path);
    }
    assert_eq!(
        get_bcv(&client),
        json!({"book_code": "TIT", "chapter": 1, "verse": 1, "to_verse": 1})
    );
}

#[test]
#[serial]
fn bcv_persists_across_restart() {
    let client = make_client();
    client.post("/api/navigation/bcv/MRK/4/35/41").dispatch();
    drop(client);
    let restarted = restarted_client();
    assert_eq!(
        get_bcv(&restarted),
        json!({"book_code": "MRK", "chapter": 4, "verse": 35, "to_verse": 41})
    );
}

#[test]
#[serial]
fn post_bcv_accepts_valid_book_codes() {
    let client = make_client();
    for code in ["GEN", "1SA", "2KI", "6AB", "A1B"] {
        assert_eq!(post_status(&client, &format!("{}/1/1", code)), Status::Ok, "{}", code);
    }
}

#[test]
#[serial]
fn post_bcv_rejects_invalid_book_codes() {
    let client = make_client();
    client.post("/api/navigation/bcv/TIT/1/1").dispatch();
    for code in ["jhn", "JH", "JOHN", "J-N", "7HN", "0HN", "J%20N", "JHn"] {
        for suffix in ["1/1", "1/1/2"] {
            let response = client
                .post(format!("/api/navigation/bcv/{}/{}", code, suffix))
                .dispatch();
            assert_eq!(response.status(), Status::BadRequest, "{} {}", code, suffix);
            let body = json_body(response);
            assert_eq!(body["is_good"], false);
            assert_eq!(body["reason_key"], "bcv_invalid_book", "{} {}", code, suffix);
        }
    }
    assert_eq!(get_bcv(&client)["book_code"], "TIT");
}

#[test]
#[serial]
fn post_bcv_rejects_zero_values() {
    let client = make_client();
    client.post("/api/navigation/bcv/TIT/1/1").dispatch();
    for path in ["JHN/0/1", "JHN/1/0", "JHN/0/1/2", "JHN/1/0/2", "JHN/1/1/0"] {
        let response = client.post(format!("/api/navigation/bcv/{}", path)).dispatch();
        assert_eq!(response.status(), Status::BadRequest, "POST {}", path);
        assert_eq!(json_body(response)["reason_key"], "bcv_invalid_numbers", "POST {}", path);
    }
    assert_eq!(
        get_bcv(&client),
        json!({"book_code": "TIT", "chapter": 1, "verse": 1, "to_verse": 1})
    );
}

#[test]
#[serial]
fn post_bcv_range_clears_alignment_like_single_verse() {
    let client = make_client();
    for path in ["JHN/3/16/18", "JHN/3/16"] {
        client.post("/api/app-state/snippet/some_snippet").dispatch();
        client.post(format!("/api/navigation/bcv/{}", path)).dispatch();
        let alignment = json_body(client.get("/api/app-state/alignment").dispatch());
        assert_eq!(alignment, json!({"snippet": null, "word": null}), "{}", path);
        let on_disk = crate::common::read_app_state_file();
        assert_eq!(on_disk["snippet"], Value::Null, "{}", path);
        assert_eq!(on_disk["word"], Value::Null, "{}", path);
    }
}
