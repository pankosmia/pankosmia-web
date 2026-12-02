use crate::utils::files::load_json;
use crate::utils::paths::OS_SLASH;

pub fn canonical_book_codes(app_resources_dir: String) -> Vec<String> {
    let versification_path = format!(
        "{}{}{}{}{}{}{}{}eng.json",
        app_resources_dir,
        OS_SLASH,
        "templates",
        OS_SLASH,
        "content_templates",
        OS_SLASH,
        "vrs",
        OS_SLASH,
    );

    let mut books = Vec::new();
    let vrs_json = load_json(&versification_path).expect("Read VRS as JSON");
    let max_verses = vrs_json["maxVerses"].as_object().expect("maxVerses");
    for (key, _value) in max_verses {
        books.push(key.clone());
    }
    books
}