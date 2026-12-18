use crate::static_vars::ALIGNMENT_UPDATE_COUNT;
use crate::structs::{AppSettings, Bcv};
use crate::utils::files::write_app_state;
use crate::utils::response::{
    not_ok_app_state_write_error_json_response, not_ok_i18n_json_response,
    ok_json_response, ok_ok_json_response,
};
use rocket::http::{ContentType, Status};
use rocket::response::status;
use rocket::{get, post, State};
use serde_json::json;
use std::sync::atomic::Ordering;

/// A book code is 3 characters, each a digit 1-6 or an upper case letter
fn is_valid_book_code(book_code: &str) -> bool {
    book_code.chars().count() == 3
        && book_code
            .chars()
            .all(|c| matches!(c, '1'..='6' | 'A'..='Z'))
}

fn bcv_params_error(
    state: &State<AppSettings>,
    book_code: &str,
    numbers: &[u16],
) -> Option<status::Custom<(ContentType, String)>> {
    let key = if !is_valid_book_code(book_code) {
        "bcv_invalid_book"
    } else if numbers.iter().any(|n| *n == 0) {
        "bcv_invalid_numbers"
    } else {
        return None;
    };
    Some(not_ok_i18n_json_response(
        state,
        Status::BadRequest,
        "app_state",
        key,
        vec![],
    ))
}

/// *`GET /bcv`*
///
/// Typically mounted as **`/api/navigation/bcv`**
///
/// Returns an object containing global BCV information
///
/// `{"book_code":"TIT","chapter":1,"verse":1, "to_verse": 1}`
#[get("/bcv")]
pub fn get_bcv(state: &State<AppSettings>) -> status::Custom<(ContentType, String)> {
    let bcv = state.bcv.lock().unwrap().clone();
    match serde_json::to_string(&bcv) {
        Ok(v) => ok_json_response(v),
        Err(e) => not_ok_i18n_json_response(
            state,
            Status::InternalServerError,
            "app_state",
            "bcv_state_parse_error",
            vec![e.to_string()],
        ),
    }
}

/// *`POST /bcv/<book_code>/<chapter>/<verse>[/<to_verse>]`*
///
/// Typically mounted as **`/api/navigation/bcv/<book_code>/<chapter>/<verse>[/<to_verse>]`**
///
/// Sets global BCV with verse range.
///
/// The book code must be 3 characters (digit 1-6 or upper case letter); chapter, verse and to_verse must be positive.
#[post("/bcv/<book_code>/<chapter>/<verse>/<to_verse>")]
pub fn post_bcv_range(
    state: &State<AppSettings>,
    book_code: &str,
    chapter: u16,
    verse: u16,
    to_verse: u16,
) -> status::Custom<(ContentType, String)> {
    if let Some(error) = bcv_params_error(state, book_code, &[chapter, verse, to_verse]) {
        return error;
    }
    let new_bcv = Bcv {
        book_code: book_code.to_string(),
        chapter,
        verse: verse,
        to_verse: to_verse,
    };
    let new_state_json = json!(
        {
            "bcv": new_bcv.clone(),
            "current_project": state.current_project.lock().unwrap().clone(),
            "snippet": null,
            "word": null,
        }
    );
    match write_app_state(state, new_state_json) {
        Ok(_) => {}
        Err(e) => {
            return not_ok_app_state_write_error_json_response(
                state,
                Status::InternalServerError,
                vec![e.to_string()],
            )
        }
    }
    *state.bcv.lock().unwrap() = new_bcv;
    *state.snippet.lock().unwrap() = None;
    *state.word.lock().unwrap() = None;
    let current_alignment_count = ALIGNMENT_UPDATE_COUNT.load(Ordering::Relaxed);
    ALIGNMENT_UPDATE_COUNT.store(current_alignment_count + 1, Ordering::Relaxed);
    ok_ok_json_response(state)
}

/// *`POST /bcv/<book_code>/<chapter>/<verse>`*
///
/// Typically mounted as **`/api/navigation/bcv/<book_code>/<chapter>/<verse>`**
///
/// Sets global BCV without verse range.
///
/// The book code must be 3 characters (digit 1-6 or upper case letter); chapter and verse must be positive.
#[post("/bcv/<book_code>/<chapter>/<verse>")]
pub fn post_bcv(
    state: &State<AppSettings>,
    book_code: &str,
    chapter: u16,
    verse: u16,
) -> status::Custom<(ContentType, String)> {
    if let Some(error) = bcv_params_error(state, book_code, &[chapter, verse]) {
        return error;
    }
    let new_bcv = Bcv {
        book_code: book_code.to_string(),
        chapter,
        verse: verse,
        to_verse: verse,
    };
    let new_state_json = json!(
        {
            "bcv": new_bcv.clone(),
            "current_project": state.current_project.lock().unwrap().clone(),
            "snippet": null,
            "word": null,
        }
    );
    match write_app_state(state, new_state_json) {
        Ok(_) => {}
        Err(e) => {
            return not_ok_app_state_write_error_json_response(
                state,
                Status::InternalServerError,
                vec![e.to_string()],
            )
        }
    }
    *state.bcv.lock().unwrap() = new_bcv;
    let mut snippet_inner = state.snippet.lock().unwrap();
    *snippet_inner = None;
    let mut word_inner = state.word.lock().unwrap();
    *word_inner = None;
    let current_alignment_count = ALIGNMENT_UPDATE_COUNT.load(Ordering::Relaxed);
    ALIGNMENT_UPDATE_COUNT.store(current_alignment_count + 1, Ordering::Relaxed);
    ok_ok_json_response(state)
}
