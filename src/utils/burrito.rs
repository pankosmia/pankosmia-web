use crate::structs::{BurritoMetadataIngredient, MetadataSummary, PankosmiaError};
use crate::utils::bcv_ref::canonical_book_codes;
use crate::utils::files::load_json;
use crate::utils::paths::{obs_template_metadata_path, repo_ingredient_path, versification_template_path, OS_SLASH};
use chksum_md5::chksum;
use jiff::{self, Timestamp};
use mime_infer;
use regex::Regex;
use serde_json::{json, Map, Value};
use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::fs::File;
use std::io;
use std::path::Path;
use walkdir::WalkDir;

pub(crate) fn copy_vrs_template(
    app_resources_dir: &String,
    repo_dir: &String,
    versification: &String,
) -> Result<Value, PankosmiaError> {
    // Get versification file as JSON
    let path_to_versification = versification_template_path(app_resources_dir, versification);
    let versification_schema = match load_json(&path_to_versification) {
        Ok(j) => j,
        Err(e) => {
            return Err(PankosmiaError(format!(
                "Could not load versification JSON: {}",
                e
            )))
        }
    };
    // Write it out to new repo
    let path_to_repo_versification = repo_ingredient_path(repo_dir, "vrs.json");
    let versification_string = serde_json::to_string(&versification_schema).expect("vrs to string");
    match std::fs::write(path_to_repo_versification, &versification_string) {
        Ok(_) => Ok(versification_schema),
        Err(e) => Err(PankosmiaError(format!(
            "Could not write versification to repo: {}",
            e
        ))),
    }
}

pub(crate) fn copy_gitignore_template(
    app_resources_dir: &String,
    repo_dir: &String,
) -> Result<(), PankosmiaError> {
    // Copy gitignore file
    let path_to_gitignore_template = format!(
        "{}{}templates{}content_templates{}gitignore.txt",
        app_resources_dir, OS_SLASH, OS_SLASH, OS_SLASH,
    );
    let gitignore_string = match std::fs::read_to_string(&path_to_gitignore_template) {
        Ok(v) => v,
        Err(e) => {
            return Err(PankosmiaError(format!(
                "Could not load gitignore template as string: {}",
                e
            )))
        }
    };
    let path_to_repo_gitignore = format!("{}{}.gitignore", repo_dir, OS_SLASH,);
    match std::fs::write(path_to_repo_gitignore, &gitignore_string) {
        Ok(_) => Ok(()),
        Err(e) => Err(PankosmiaError(format!(
            "Could not write gitignore to repo: {}",
            e
        ))),
    }
}

pub(crate) fn language_name_from_code(
    app_resources_dir: &String,
    language_code: String,
    supplied_language_name: Option<String>,
) -> Result<String, PankosmiaError> {
    // Custom language begins with x- and name must be provided
    // Non-custom language must be in lookup, provided name is ignored
    // First regex validate the bcp47 string
    let bcp_regex = Regex::new("^(((en-GB-oed|i-ami|i-bnn|i-default|i-enochian|i-hak|i-klingon|i-lux|i-mingo|i-navajo|i-pwn|i-tao|i-tay|i-tsu|sgn-BE-FR|sgn-BE-NL|sgn-CH-DE)|(art-lojban|cel-gaulish|no-bok|no-nyn|zh-guoyu|zh-hakka|zh-min|zh-min-nan|zh-xiang))|((([A-Za-z]{2,3}(-([A-Za-z]{3}(-[A-Za-z]{3}){0,2}))?)|[A-Za-z]{4}|[A-Za-z]{5,8})(-([A-Za-z]{4}))?(-([A-Za-z]{2}|[0-9]{3}))?(-([A-Za-z0-9]{5,8}|[0-9][A-Za-z0-9]{3}))*(-([0-9A-WY-Za-wy-z](-[A-Za-z0-9]{2,8})+))*(-(x(-[A-Za-z0-9]{1,8})+))?)|(x(-[A-Za-z0-9]{1,8})+))$").expect("bcp regex");
    if !bcp_regex.is_match(&language_code) {
        return Err(PankosmiaError(format!(
            "Language code '{}' is not Scripture Burrito schema valid",
            &language_code
        )));
    }
    // To x- or not to x-
    if language_code.starts_with("x-") {
        match supplied_language_name {
            Some(n) => Ok(n),
            None => Err(PankosmiaError(format!(
                "Language code '{}' is custom ('x-') but no language name has been provided",
                &language_code
            ))),
        }
    } else {
        // Read language lookup
        let path_to_language_lookup = format!(
            "{}{}app_resources{}lookups{}bcp47-language_codes.json",
            app_resources_dir, OS_SLASH, OS_SLASH, OS_SLASH,
        );

        let language_lookup_json = match load_json(&path_to_language_lookup) {
            Ok(v) => v,
            Err(e) => {
                return Err(PankosmiaError(format!(
                    "Could not load and parse language lookup: {}",
                    e
                )));
            }
        };

        // Split non-x- name on first dash to get iso 639-[13] code for lookup
        let mut language_code_bits = language_code
            .split("-")
            .collect::<std::collections::VecDeque<&str>>();
        // Attempt to lookup that language code
        let mut language_name = match language_lookup_json[language_code_bits[0]].as_object() {
            Some(r) => match r["en"].as_str() {
                Some(name) => name.to_string(),
                None => {
                    return Err(PankosmiaError(format!(
                        "Language code '{}' has no English name in the BCP47 lookup table",
                        &language_code
                    )))
                }
            },
            None => {return Err(PankosmiaError(format!(
                    "Language code '{}' is not custom (no 'x-') but has not been found in the BCP47 lookup table",
                    &language_code
                )))}
        };
        // Add any bcp47 qualifiers to name if necessary
        if language_code_bits.len() > 1 {
            language_code_bits.pop_front();
            let language_code_bits_vec = Into::<Vec<&str>>::into(language_code_bits);
            language_name = format!("{} ({})", &language_name, language_code_bits_vec.join(" "));
        }
        Ok(language_name)
    }
}

pub(crate) fn summary_metadata_from_file(
    repo_metadata_path: String,
) -> Result<MetadataSummary, io::Error> {
    let raw_metadata_struct = load_json(&repo_metadata_path)?;
    let current_scope_values =
        match raw_metadata_struct["type"]["flavorType"]["currentScope"].as_object() {
            Some(v) => v,
            None => &Map::new(),
        };
    let mut book_codes = Vec::new();
    for (map_key, _) in current_scope_values.clone().iter() {
        book_codes.push(format!("{}", map_key));
    }
    let missing = |what: &str| {
        io::Error::new(
            io::ErrorKind::InvalidData,
            format!("Missing or invalid {} in metadata", what),
        )
    };
    let primary_obj = raw_metadata_struct["identification"]["primary"]
        .as_object()
        .ok_or_else(|| missing("identification primary"))?; // Map containing idServer as key
    let first_primary_obj = primary_obj
        .iter()
        .next()
        .and_then(|(_, v)| v.as_object())
        .ok_or_else(|| missing("first primary value"))?; // Map containing abbreviation as key
    let repo_obj = first_primary_obj
        .iter()
        .next()
        .and_then(|(_, v)| v.as_object())
        .ok_or_else(|| missing("first idServer value"))?;
    let timestamp_str = repo_obj
        .get("timestamp")
        .and_then(|v| v.as_str())
        .ok_or_else(|| missing("timestamp"))?;
    let epoch_timestamp: u64 =
        match jiff::fmt::temporal::DateTimeParser::new().parse_timestamp(timestamp_str) {
            Ok(ts) => ts.as_second().try_into().unwrap_or(0),
            Err(_) => Timestamp::UNIX_EPOCH.as_second().try_into().unwrap_or(0),
        };
    Ok(MetadataSummary {
        name: raw_metadata_struct["identification"]["name"]["en"]
            .as_str()
            .ok_or_else(|| missing("identification name"))?
            .to_string(),
        description: match raw_metadata_struct["identification"]["description"]["en"].clone() {
            Value::String(v) => v.as_str().to_string(),
            Value::Null => "".to_string(),
            _ => "?".to_string(),
        },
        abbreviation: match raw_metadata_struct["identification"]["abbreviation"]["en"].clone() {
            Value::String(v) => v.as_str().to_string(),
            Value::Null => "".to_string(),
            _ => "?".to_string(),
        },
        generated_date: match raw_metadata_struct["meta"]["dateCreated"].clone() {
            Value::String(v) => v.as_str().to_string(),
            Value::Null => "".to_string(),
            _ => "?".to_string(),
        },
        flavor_type: raw_metadata_struct["type"]["flavorType"]["name"]
            .as_str()
            .ok_or_else(|| missing("flavorType name"))?
            .to_string(),
        flavor: raw_metadata_struct["type"]["flavorType"]["flavor"]["name"]
            .as_str()
            .ok_or_else(|| missing("flavor name"))?
            .to_string(),
        language_code: raw_metadata_struct["languages"][0]["tag"]
            .as_str()
            .ok_or_else(|| missing("first language tag"))?
            .to_string(),
        language_name: raw_metadata_struct["languages"][0]["name"]["en"]
            .as_str()
            .ok_or_else(|| missing("first language name"))?
            .to_string(),
        script_direction: match raw_metadata_struct["languages"][0]["scriptDirection"].clone() {
            Value::String(v) => v.as_str().to_string(),
            _ => "?".to_string(),
        },
        copyright: match raw_metadata_struct["copyright"]["shortStatements"][0]["statement"].clone()
        {
            Value::String(v) => v.as_str().to_string(),
            _ => "?".to_string(),
        },
        book_codes: book_codes,
        timestamp: epoch_timestamp,
    })
}

pub(crate) fn destination_parent(destination: String) -> String {
    let mut destination_steps: Vec<_> = destination.split("/").collect();
    destination_steps.pop();
    let destination_steps_array = destination_steps
        .iter()
        .map(|e| format!("{:?}", e).replace("\"", ""))
        .collect::<Vec<String>>();
    destination_steps_array.join("/")
}

pub fn ingredients_metadata_from_files(
    app_resources_dir: String,
    repo_path: String,
) -> Result<BTreeMap<String, BurritoMetadataIngredient>, PankosmiaError> {
    let mut ingredients = BTreeMap::new();
    for entry in WalkDir::new(&repo_path) {
        let entry_string = entry
            .map_err(|e| PankosmiaError(format!("Could not read ingredients entry: {}", e)))?
            .path()
            .display()
            .to_string();
        if Path::new(&entry_string).is_file() {
            let truncated_entry_string = entry_string.replace(&repo_path, "");
            if !truncated_entry_string.starts_with(".")
                && !truncated_entry_string.contains(format!("{}.", OS_SLASH).as_str())
            {
                let mut ingredient_scope: Option<Value> = None;
                let entry_copy = truncated_entry_string.clone();
                let file_path_parts: Vec<_> = entry_copy.split(OS_SLASH).collect();
                let file_name_parts: Vec<_> = match file_path_parts.last() {
                    Some(last_part) => last_part.split(".").collect(),
                    None => continue,
                };
                if file_name_parts.len() < 2 {
                    continue;
                }
                if file_name_parts[0] == "metadata" && file_name_parts[1] == "json" {
                    continue;
                }
                if file_name_parts.len() == 3 && file_name_parts[2] == "bak" {
                    continue;
                }
                let file_part1 = file_name_parts[0];
                // Scope
                let bible_regex = Regex::new("^[1-6A-Z]{3}$").expect("Bible regex");
                let book_string = file_part1.to_string();
                if bible_regex.is_match(&file_part1)
                    && canonical_book_codes(app_resources_dir.clone())?.contains(&book_string)
                {
                    ingredient_scope = Some(json!({file_part1.to_string(): []}));
                }
                // Size
                let ingredient_size = fs::metadata(&entry_string)
                    .map_err(|e| PankosmiaError(format!("Could not read size of {}: {}", entry_string, e)))?
                    .len();
                // md5
                let chk_file = File::open(&entry_string)
                    .map_err(|e| PankosmiaError(format!("Could not open {}: {}", entry_string, e)))?;
                let ingredient_md5 = chksum(chk_file)
                    .map_err(|e| PankosmiaError(format!("Could not checksum {}: {}", entry_string, e)))?
                    .to_string();
                // mimeType
                let ingredient_mime_type = match mime_infer::from_path(&entry_string).first() {
                    Some(mime_type) => mime_type.to_string(),
                    None => {
                        if file_name_parts.len() == 2
                            && (file_name_parts[1] == "usfm" || file_name_parts[1] == "vrs")
                        {
                            "text/plain".to_string()
                        } else {
                            "application/octet-stream".to_string()
                        }
                    }
                };
                let ingredient_details = BurritoMetadataIngredient {
                    checksum: json!({"md5": ingredient_md5}),
                    mimeType: ingredient_mime_type.to_string(),
                    size: ingredient_size as usize,
                    scope: ingredient_scope,
                    role: None,
                };
                ingredients.insert(
                    truncated_entry_string
                        .replace("\\", "/")
                        .replace("/ingredients/", "ingredients/"),
                    ingredient_details,
                );
            }
        }
    }
    Ok(ingredients)
}

pub fn ingredients_scopes_from_files(
    app_resources_dir: String,
    repo_path: String,
) -> Result<BTreeMap<String, Value>, PankosmiaError> {
    let mut scopes = BTreeMap::new();
    let ingredients_map = ingredients_metadata_from_files(app_resources_dir, repo_path)?;
    for (_key, value) in ingredients_map.iter() {
        if let Some(scope_object_value) = &value.scope {
            let scope_object = scope_object_value
                .as_object()
                .ok_or_else(|| PankosmiaError("Ingredient scope is not an object".to_string()))?;
            for (jk, jv) in scope_object {
                scopes.insert(jk.to_string(), jv.clone());
            }
        }
    }
    Ok(scopes)
}

/// The OBS scope is fixed (all the stories), so it is taken from the textStories metadata template
pub fn scopes_from_obs_template(
    app_resources_dir: &str,
) -> Result<BTreeMap<String, Value>, PankosmiaError> {
    let template_path = obs_template_metadata_path(app_resources_dir);
    let template_string = fs::read_to_string(&template_path)
        .map_err(|e| PankosmiaError(format!("Could not read {}: {}", template_path, e)))?;
    // Blank out the %%PLACEHOLDERS%% so that the template is valid JSON
    let placeholder = Regex::new(r"%%[A-Z_]+%%").expect("placeholder regex");
    let template: Value = serde_json::from_str(&placeholder.replace_all(&template_string, ""))
        .map_err(|e| PankosmiaError(format!("Could not parse {}: {}", template_path, e)))?;
    let scope = template["type"]["flavorType"]["currentScope"]
        .as_object()
        .ok_or_else(|| PankosmiaError("OBS template currentScope is not an object".to_string()))?;
    Ok(scope.iter().map(|(k, v)| (k.clone(), v.clone())).collect())
}

fn scopes_set(translation_plan_value: Value) -> Result<BTreeSet<String>, PankosmiaError> {
    let mut plan_books = BTreeSet::new();
    let translation_plan_sections = translation_plan_value["sections"]
        .as_array()
        .ok_or_else(|| PankosmiaError("Translation plan sections is not an array".to_string()))?;
    for section in translation_plan_sections.iter() {
        let book_code = section["bookCode"]
            .as_str()
            .ok_or_else(|| PankosmiaError("Translation plan bookCode is not a string".to_string()))?
            .to_string();
        plan_books.insert(book_code);
    }
    Ok(plan_books)
}

pub fn scopes_string_from_plan(translation_plan_value: Value) -> Result<String, PankosmiaError> {
    let plan_books = scopes_set(translation_plan_value)?;
    let scope_string = plan_books
        .iter()
        .map(|b| format!("\"{}\": {{}}", b))
        .collect::<Vec<_>>()
        .join(", ");
    Ok(scope_string)
}

pub fn scopes_from_plan(translation_plan_value: Value) -> Result<BTreeMap<String, Value>, PankosmiaError> {
    let plan_books = scopes_set(translation_plan_value)?;
    let mut book_map = BTreeMap::new();
    for book in plan_books {
        book_map.insert(book, json!([]));
    }
    Ok(book_map)
}
