use crate::structs::{BurritoMetadata, BurritoMetadataShapeError, EditMetadataRecord, PankosmiaError};
use crate::utils::burrito::{ingredients_metadata_from_files, language_name_from_code};
use crate::utils::time::utc_now_timestamp_string;
use serde_json::{json, Map, Value};
use uuid::Uuid;

type BurritoMetadataShapeResult<T> = Result<T, BurritoMetadataShapeError>;

fn child_object_mut<'a>(
    parent: &'a mut Map<String, Value>,
    key: &str,
    path: &str,
) -> BurritoMetadataShapeResult<&'a mut Map<String, Value>> {
    parent
        .get_mut(key)
        .ok_or_else(|| BurritoMetadataShapeError::MissingKey(path.to_string()))?
        .as_object_mut()
        .ok_or_else(|| BurritoMetadataShapeError::NotObject(path.to_string()))
}

fn first_child_object_mut<'a>(
    parent: &'a mut Map<String, Value>,
    path: &str,
) -> BurritoMetadataShapeResult<&'a mut Map<String, Value>> {
    parent
        .values_mut()
        .next()
        .ok_or_else(|| BurritoMetadataShapeError::Empty(path.to_string()))?
        .as_object_mut()
        .ok_or_else(|| BurritoMetadataShapeError::NotObject(path.to_string()))
}

fn identification_mut(metadata: &mut BurritoMetadata) -> BurritoMetadataShapeResult<&mut Map<String, Value>> {
    metadata
        .identification
        .as_object_mut()
        .ok_or_else(|| BurritoMetadataShapeError::NotObject("identification".to_string()))
}

pub fn stamp_burrito_metadata_meta(metadata: &mut BurritoMetadata, now: &str) -> BurritoMetadataShapeResult<()> {
    metadata
        .meta
        .as_object_mut()
        .ok_or_else(|| BurritoMetadataShapeError::NotObject("meta".to_string()))?
        .insert("dateCreated".to_string(), Value::String(now.to_string()));
    Ok(())
}

pub fn stamp_burrito_metadata_primary_identification(
    metadata: &mut BurritoMetadata,
    now: &str,
) -> BurritoMetadataShapeResult<()> {
    let identification = identification_mut(metadata)?;
    let primary = child_object_mut(identification, "primary", "identification.primary")?;
    let org = first_child_object_mut(primary, "identification.primary")?;
    let abbr = first_child_object_mut(org, "identification.primary.<org>")?;
    abbr.insert(
        "revision".to_string(),
        Value::String(Uuid::new_v4().to_string()),
    );
    abbr.insert("timestamp".to_string(), Value::String(now.to_string()));
    Ok(())
}

/// Updates the meta timestamp and the identification revision and timestamp.
pub fn stamp_burrito_metadata(metadata: &mut BurritoMetadata) -> BurritoMetadataShapeResult<()> {
    let now = utc_now_timestamp_string();
    stamp_burrito_metadata_meta(metadata, &now)?;
    stamp_burrito_metadata_primary_identification(metadata, &now)
}

pub fn edit_burrito_metadata_identity(
    metadata: &mut BurritoMetadata,
    edits: &EditMetadataRecord,
) -> BurritoMetadataShapeResult<()> {
    let identification = identification_mut(metadata)?;
    let name = child_object_mut(identification, "name", "identification.name")?;
    name.insert("en".to_string(), Value::String(edits.name.clone()));
    let name_copy = name.clone();
    // A missing description starts as a copy of the name
    if !matches!(identification.get("description"), Some(Value::Object(_))) {
        identification.insert("description".to_string(), Value::Object(name_copy));
    }
    child_object_mut(identification, "description", "identification.description")?
        .insert("en".to_string(), Value::String(edits.description.clone()));
    child_object_mut(identification, "abbreviation", "identification.abbreviation")?
        .insert("en".to_string(), Value::String(edits.abbreviation.clone()));
    Ok(())
}

pub fn edit_burrito_metadata_language(
    metadata: &mut BurritoMetadata,
    edits: &EditMetadataRecord,
    app_resources_dir: &String,
) -> BurritoMetadataShapeResult<()> {
    let language_name = language_name_from_code(
        app_resources_dir,
        edits.language_code.clone(),
        edits.language_name.clone(),
    )
    .map_err(|e| BurritoMetadataShapeError::Language(e.0))?;
    let language = metadata
        .languages
        .first_mut()
        .ok_or_else(|| BurritoMetadataShapeError::Empty("languages".to_string()))?;
    language.tag = edits.language_code.clone();
    language
        .name
        .get_mut()
        .unwrap_or_else(|e| e.into_inner())
        .insert("en".to_string(), language_name);
    language.scriptDirection = Some(edits.script_direction.clone());
    Ok(())
}

pub fn edit_burrito_metadata_copyright(
    metadata: &mut BurritoMetadata,
    edits: &EditMetadataRecord,
) -> BurritoMetadataShapeResult<()> {
    let copyright = metadata
        .copyright
        .as_object_mut()
        .ok_or_else(|| BurritoMetadataShapeError::NotObject("copyright".to_string()))?;
    // shortStatements may not exist beforehand
    copyright
        .entry("shortStatements")
        .or_insert_with(|| json!([{}]))
        .as_array_mut()
        .ok_or_else(|| BurritoMetadataShapeError::NotArray("copyright.shortStatements".to_string()))?
        .first_mut()
        .ok_or_else(|| BurritoMetadataShapeError::Empty("copyright.shortStatements".to_string()))?
        .as_object_mut()
        .ok_or_else(|| {
            BurritoMetadataShapeError::NotObject("copyright.shortStatements[0]".to_string())
        })?
        .insert("statement".to_string(), Value::String(edits.copyright.clone()));
    Ok(())
}

/// Applies the user edits, after stamping the metadata.
pub fn edit_burrito_metadata(
    app_resources_dir: &String,
    metadata: &mut BurritoMetadata,
    edits: &EditMetadataRecord,
) -> BurritoMetadataShapeResult<()> {
    stamp_burrito_metadata(metadata)?;
    edit_burrito_metadata_identity(metadata, edits)?;
    edit_burrito_metadata_language(metadata, edits, app_resources_dir)?;
    edit_burrito_metadata_copyright(metadata, edits)
}

pub fn remake_burrito_metadata_ingredients(
    metadata: &mut BurritoMetadata,
    app_resources_dir: &String,
    repo_path: &String,
) -> Result<(), PankosmiaError> {
    let new_ingredients =
        ingredients_metadata_from_files(app_resources_dir.clone(), repo_path.clone())?;
    *metadata
        .ingredients
        .get_mut()
        .unwrap_or_else(|e| e.into_inner()) = new_ingredients;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn metadata_from(identification: Value, copyright: Value) -> BurritoMetadata {
        serde_json::from_value(json!({
            "format": "scripture burrito",
            "meta": {},
            "idAuthorities": {},
            "identification": identification,
            "languages": [],
            "type": {},
            "confidential": false,
            "ingredients": {},
            "copyright": copyright
        }))
        .expect("test metadata")
    }

    fn good_identification() -> Value {
        json!({
            "primary": {"org": {"abbr": {"revision": "1", "timestamp": "t"}}},
            "name": {"en": "n"},
            "abbreviation": {"en": "a"}
        })
    }

    fn edits() -> EditMetadataRecord {
        EditMetadataRecord {
            name: "N".to_string(),
            description: "D".to_string(),
            abbreviation: "A".to_string(),
            language_code: "x-foo".to_string(),
            language_name: Some("Foo".to_string()),
            script_direction: "ltr".to_string(),
            copyright: "C".to_string(),
        }
    }

    #[test]
    fn stamp_updates_revision_and_timestamp() {
        let mut md = metadata_from(good_identification(), json!({}));
        stamp_burrito_metadata_primary_identification(&mut md, "now").expect("stamp");
        let abbr = &md.identification["primary"]["org"]["abbr"];
        assert_eq!(abbr["timestamp"], "now");
        assert_ne!(abbr["revision"], "1");
    }

    #[test]
    fn stamp_reports_missing_primary() {
        let mut md = metadata_from(json!({}), json!({}));
        assert_eq!(
            stamp_burrito_metadata_primary_identification(&mut md, "now"),
            Err(BurritoMetadataShapeError::MissingKey(
                "identification.primary".to_string()
            ))
        );
    }

    #[test]
    fn stamp_reports_empty_primary() {
        let mut md = metadata_from(json!({"primary": {}}), json!({}));
        assert_eq!(
            stamp_burrito_metadata_primary_identification(&mut md, "now"),
            Err(BurritoMetadataShapeError::Empty(
                "identification.primary".to_string()
            ))
        );
    }

    #[test]
    fn meta_must_be_object() {
        let mut md = metadata_from(good_identification(), json!({}));
        md.meta = json!("nope");
        assert_eq!(
            stamp_burrito_metadata_meta(&mut md, "now"),
            Err(BurritoMetadataShapeError::NotObject("meta".to_string()))
        );
    }

    #[test]
    fn identity_edits_names_and_copies_name_to_missing_description() {
        let mut md = metadata_from(good_identification(), json!({}));
        edit_burrito_metadata_identity(&mut md, &edits()).expect("identity");
        assert_eq!(md.identification["name"]["en"], "N");
        assert_eq!(md.identification["description"]["en"], "D");
        assert_eq!(md.identification["abbreviation"]["en"], "A");
    }

    #[test]
    fn identity_reports_missing_abbreviation() {
        let mut md = metadata_from(json!({"name": {}}), json!({}));
        assert_eq!(
            edit_burrito_metadata_identity(&mut md, &edits()),
            Err(BurritoMetadataShapeError::MissingKey(
                "identification.abbreviation".to_string()
            ))
        );
    }

    #[test]
    fn language_reports_empty_languages() {
        let mut md = metadata_from(good_identification(), json!({}));
        assert_eq!(
            edit_burrito_metadata_language(&mut md, &edits(), &String::new()),
            Err(BurritoMetadataShapeError::Empty("languages".to_string()))
        );
    }

    #[test]
    fn copyright_adds_missing_short_statements() {
        let mut md = metadata_from(good_identification(), json!({}));
        edit_burrito_metadata_copyright(&mut md, &edits()).expect("copyright");
        assert_eq!(md.copyright["shortStatements"][0]["statement"], "C");
    }

    #[test]
    fn copyright_reports_empty_short_statements() {
        let mut md = metadata_from(good_identification(), json!({"shortStatements": []}));
        assert_eq!(
            edit_burrito_metadata_copyright(&mut md, &edits()),
            Err(BurritoMetadataShapeError::Empty(
                "copyright.shortStatements".to_string()
            ))
        );
    }
}
