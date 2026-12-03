use crate::structs::{
    BurritoMetadata, BurritoMetadataIngredient, EditMetadataRecord, MetadataSummary, PankosmiaError,
};
use crate::utils::bcv_ref::canonical_book_codes;
use crate::utils::files::load_json;
use crate::utils::paths::{repo_ingredient_path, versification_template_path, OS_SLASH};
use crate::utils::time::utc_now_timestamp_string;
use chksum_md5::chksum;
use jiff::{self, Timestamp};
use mime_infer;
use regex::Regex;
use rocket::serde::json::Json;
use serde_json::{json, Map, Value};
use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::fs::File;
use std::io;
use std::path::Path;
use uuid::Uuid;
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
            Some(r) => r["en"].as_str().expect("English language name").to_string(),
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
    let primary_obj = raw_metadata_struct["identification"]["primary"]
        .as_object()
        .expect("identification primary as object"); // Map containing idServer as key
    let first_primary_obj = primary_obj
        .iter()
        .next()
        .expect("1st primary value")
        .1
        .as_object()
        .expect("1st primary object"); // Map containing abbreviation as key
    let repo_obj = first_primary_obj
        .iter()
        .next()
        .expect("1st idServer value")
        .1
        .as_object()
        .expect("1st idServer object");
    let timestamp_str = repo_obj["timestamp"].as_str().expect("timestamp as str");
    let epoch_timestamp: u64 =
        match jiff::fmt::temporal::DateTimeParser::new().parse_timestamp(timestamp_str) {
            Ok(ts) => ts.as_second().try_into().expect("ts as sec"),
            Err(_) => Timestamp::UNIX_EPOCH
                .as_second()
                .try_into()
                .expect("unix epoch as second"),
        };
    Ok(MetadataSummary {
        name: raw_metadata_struct["identification"]["name"]["en"]
            .as_str()
            .expect("en name as str")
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
            .expect("flavorType name")
            .to_string(),
        flavor: raw_metadata_struct["type"]["flavorType"]["flavor"]["name"]
            .as_str()
            .expect("flavor name")
            .to_string(),
        language_code: raw_metadata_struct["languages"][0]["tag"]
            .as_str()
            .expect("first language tag")
            .to_string(),
        language_name: raw_metadata_struct["languages"][0]["name"]["en"]
            .as_str()
            .expect("first language en name")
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
    destination_steps.pop().expect("destination steps pop");
    let destination_steps_array = destination_steps
        .iter()
        .map(|e| format!("{:?}", e).replace("\"", ""))
        .collect::<Vec<String>>();
    destination_steps_array.join("/")
}

pub fn ingredients_metadata_from_files(
    app_resources_dir: String,
    repo_path: String,
) -> BTreeMap<String, BurritoMetadataIngredient> {
    let mut ingredients = BTreeMap::new();
    for entry in WalkDir::new(&repo_path) {
        let entry_string = entry
            .expect("ingredients entry string")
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
                let file_name_parts: Vec<_> = file_path_parts
                    .last()
                    .expect("file name parts")
                    .split(".")
                    .collect();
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
                    && canonical_book_codes(app_resources_dir.clone()).contains(&book_string)
                {
                    ingredient_scope = Some(json!({file_part1.to_string(): []}));
                }
                // Size
                let ingredient_size = fs::metadata(&entry_string).expect("ingredient size").len();
                // md5
                let chk_file = File::open(&entry_string).expect("Open chk file");
                let ingredient_md5 = chksum(chk_file).expect("ingredient md5").to_string();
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
    ingredients
}

pub fn ingredients_scopes_from_files(
    app_resources_dir: String,
    repo_path: String,
) -> BTreeMap<String, Value> {
    let mut scopes = BTreeMap::new();
    let ingredients_map = ingredients_metadata_from_files(app_resources_dir, repo_path);
    for (_key, value) in ingredients_map.iter() {
        match value.clone().scope {
            None => {}
            Some(_) => {
                let scope_object_value = value.clone().scope.expect("scope object value");
                let scope_object = scope_object_value.as_object().expect("scope object");
                for (jk, jv) in scope_object {
                    scopes.insert(jk.to_string(), jv.clone());
                }
            }
        }
    }
    scopes
}

fn scopes_set(translation_plan_value: Value) -> BTreeSet<String> {
    let mut plan_books = BTreeSet::new();
    let translation_plan_object = translation_plan_value.as_object().expect("plan as object");
    let translation_plan_sections = translation_plan_object["sections"]
        .as_array()
        .expect("plan sections as array")
        .to_vec();
    for section in translation_plan_sections.iter() {
        let book_code = section["bookCode"]
            .as_str()
            .expect("bookCode as string")
            .to_string();
        plan_books.insert(book_code);
    }
    plan_books
}

pub fn scopes_string_from_plan(translation_plan_value: Value) -> String {
    let plan_books = scopes_set(translation_plan_value);
    let scope_string = plan_books
        .iter()
        .map(|b| format!("\"{}\": {{}}", b))
        .collect::<Vec<_>>()
        .join(", ");
    scope_string
}

pub fn scopes_from_plan(translation_plan_value: Value) -> BTreeMap<String, Value> {
    let plan_books = scopes_set(translation_plan_value);
    let mut book_map = BTreeMap::new();
    for book in plan_books {
        book_map.insert(book, json!([]));
    }
    book_map
}

pub fn edit_metadata(
    app_resources_dir: String,
    metadata: BurritoMetadata,
    edits: Json<EditMetadataRecord>,
) -> Result<BurritoMetadata, PankosmiaError> {
    let mut metadata_struct = metadata;
    // Update timestamps, revision
    let now_time = utc_now_timestamp_string();
    // - meta timestamp
    let mut meta_obj: Map<String, Value> = match metadata_struct.meta.as_object() {
        Some(o) => o.clone(),
        None => return Err(PankosmiaError("no_meta_object".to_string())),
    };
    meta_obj.insert("dateCreated".to_string(), Value::String(now_time.clone()));
    metadata_struct.meta = match serde_json::to_value(meta_obj) {
        Ok(s) => s,
        Err(e) => {
            return Err(PankosmiaError(format!(
                "could_not_make_value_from_meta : {}",
                e
            )))
        }
    };
    // - find identification abbr object (needed to find timestamp and revision)
    let mut identification_obj: Map<String, Value> =
        match metadata_struct.identification.as_object() {
            Some(o) => o.clone(),
            None => {
                return Err(PankosmiaError(
                    "could_not_make_object_from_identification".to_string(),
                ))
            }
        };
    let mut primary_obj = match identification_obj["primary"].as_object() {
        Some(o) => o.clone(),
        None => {
            return Err(PankosmiaError(
                "could_not_make_object_from_primary".to_string(),
            ))
        }
    };
    let first_primary_org_tuple = match primary_obj.iter().next() {
        Some(f) => f,
        None => {
            return Err(PankosmiaError(
                "could_not_get_first_primary_org_tuple".to_string(),
            ))
        }
    };
    let first_primary_org_key = first_primary_org_tuple.0;
    let mut first_primary_org = match first_primary_org_tuple.1.as_object() {
        Some(o) => o.clone(),
        None => {
            return Err(PankosmiaError(
                "could_not_get_first_primary_org".to_string(),
            ))
        }
    };
    let first_primary_abbr_tuple = match first_primary_org.iter().next() {
        Some(t) => t.clone(),
        None => {
            return Err(PankosmiaError(
                "could_not_get_first_primary_org_abbr_tuple".to_string(),
            ))
        }
    };
    let first_primary_abbr_key = first_primary_abbr_tuple.0;
    let mut first_primary_abbr = match first_primary_abbr_tuple.1.as_object() {
        Some(o) => o.clone(),
        None => {
            return Err(PankosmiaError(
                "could_not_get_first_primary_org_abbr".to_string(),
            ))
        }
    };
    let new_revision = Uuid::new_v4().to_string();
    first_primary_abbr.insert("revision".to_string(), Value::String(new_revision));
    // - identification timestamp
    first_primary_abbr.insert("timestamp".to_string(), Value::String(now_time));

    // Update primary in identification
    first_primary_org.insert(
        first_primary_abbr_key.clone(),
        match serde_json::to_value(first_primary_abbr) {
            Ok(v) => v,
            Err(e) => {
                return Err(PankosmiaError(format!(
                    "could_not_make_value_from_primary_abbr : {}",
                    e
                )))
            }
        },
    );
    primary_obj.insert(
        first_primary_org_key.clone(),
        match serde_json::to_value(first_primary_org) {
            Ok(v) => v,
            Err(e) => {
                return Err(PankosmiaError(format!(
                    "could_not_make_value_from_first_primary_org : {}",
                    e
                )))
            }
        },
    );
    identification_obj.insert("primary".to_string(), Value::Object(primary_obj));

    // Edit identity info (name, description, abbreviation)
    // Directly in identification as lang/text tuples
    let mut name_obj = match identification_obj["name"].as_object() {
        Some(o) => o.clone(),
        None => {
            return Err(PankosmiaError(
                "could_not_get_identification_name_as_object".to_string(),
            ))
        }
    };
    name_obj.insert("en".to_string(), Value::String(edits.name.clone()));
    identification_obj.insert("name".to_string(), Value::Object(name_obj.clone()));

    let mut description_obj = match identification_obj["description"].as_object() {
        Some(o) => o.clone(),
        None => name_obj.clone(),
    };
    description_obj.insert("en".to_string(), Value::String(edits.description.clone()));
    identification_obj.insert("description".to_string(), Value::Object(description_obj));

    let mut abbreviation_obj = match identification_obj["abbreviation"].as_object() {
        Some(o) => o.clone(),
        None => {
            return Err(PankosmiaError(
                "could_not_get_identification_abbr_as_object".to_string(),
            ))
        }
    };
    abbreviation_obj.insert("en".to_string(), Value::String(edits.abbreviation.clone()));
    identification_obj.insert("abbreviation".to_string(), Value::Object(abbreviation_obj));

    // Update identification
    metadata_struct.identification = match serde_json::to_value(identification_obj) {
        Ok(v) => v,
        Err(e) => {
            return Err(PankosmiaError(format!(
                "could_not_make_value_from_new_identification : {}",
                e
            )))
        }
    };

    // Edit language (code => tag, name => BTreeMap, scriptDirection => Option)
    // Need if no language_name, look up from code
    let language_name = match language_name_from_code(
        &app_resources_dir,
        edits.language_code.clone(),
        edits.language_name.clone(),
    ) {
        Ok(ln) => ln,
        Err(e) => {
            return Err(PankosmiaError(format!(
                "Could not read or infer language name: {}",
                e
            )))
        }
    };
    metadata_struct.languages[0].tag = edits.language_code.clone();
    metadata_struct.languages[0]
        .name
        .lock()
        .expect("lock on language name")
        .insert("en".to_string(), language_name);
    metadata_struct.languages[0].scriptDirection = Some(edits.script_direction.clone());

    // Edit copyright shortStatements which may not exist beforehand
    let mut short_statements_array = match metadata_struct.copyright["shortStatements"].as_array() {
        Some(a) => a.clone(),
        None => {
            metadata_struct.copyright["shortStatements"] = json!([{}]);
            match metadata_struct.copyright["shortStatements"].as_array() {
                Some(a2) => a2.clone(),
                None => panic!("No shortStatements array after attempting to add it"),
            }
        }
    };
    let mut short_statement = match short_statements_array[0].as_object_mut() {
        Some(o) => o.clone(),
        None => {
            return Err(PankosmiaError(
                "could_not_get_shortStatement_object".to_string(),
            ))
        }
    };
    short_statement.insert("en".to_string(), Value::from(edits.copyright.clone()));
    short_statements_array[0] = Value::from(short_statement);
    metadata_struct.copyright["shortStatements"] = Value::from(short_statements_array);
    Ok(metadata_struct)
}
