use crate::structs::AppSettings;

/// The user's languages in order of preference, with "en" added at the end if not specified,
/// since all terms are expected to have English i18n.
pub(crate) fn languages_with_english_fallback(app_settings: &AppSettings) -> Vec<String> {
    let mut languages = app_settings.languages.lock().unwrap_or_else(|e| e.into_inner()).clone();
    if !languages.iter().any(|l| l == "en") {
        languages.push("en".to_string());
    }
    languages
}

pub(crate) fn do_i18n(app_settings: &AppSettings, category: &str, key: &str, substitutions: Vec<String>) -> (bool, String, String) {
    let mut res = (false, key.to_string(), key.to_string());
    let i18n = &app_settings.i18n;
    let full_key = format!("{}--{}", &category, &key);
    if i18n.contains_key(&full_key) {
            let key_i18n = &i18n[&full_key].clone();
            let languages = languages_with_english_fallback(app_settings);
            for language in languages {
                if key_i18n.contains_key(&language) {
                    let mut localized = key_i18n[&language].clone();
                    for substitution in substitutions {
                        localized = localized.replacen("{}", substitution.as_str(), 1)
                    }
                    res = (true, key.to_string(), localized.to_string());
                    break;
                }
            }
        }
    res
}
/// Entries of a JSON object found in i18n.json at `location`. If the value is not an object,
/// prints a warning and yields nothing, so that one malformed entry does not break the whole response.
pub(crate) fn i18n_object_entries<'a>(
    value: &'a serde_json::Value,
    location: &str,
) -> impl Iterator<Item = (&'a String, &'a serde_json::Value)> {
    let entries = value.as_object();
    if entries.is_none() {
        println!(
            "WARNING: i18n.json: expected a JSON object at '{}', skipping it",
            location
        );
    }
    entries.into_iter().flatten()
}
