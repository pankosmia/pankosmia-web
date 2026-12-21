use crate::structs::RemoteRepoRecord;
use serde_json::Value;

fn required_str(json_record: &Value, field: &str) -> String {
    json_record[field]
        .as_str()
        .unwrap_or_else(|| panic!("remote repo record field '{}' is missing or not a string: {}", field, json_record))
        .to_string()
}

fn optional_str(value: &Value) -> String {
    value.as_str().unwrap_or("").to_string()
}

/// Maps one repo record from a Gitea server's JSON response to our own RemoteRepoRecord
pub(crate) fn remote_repo_record_from_json(json_record: &Value) -> RemoteRepoRecord {
    RemoteRepoRecord {
        name: required_str(json_record, "name"),
        title: required_str(json_record, "title"),
        abbreviation: required_str(json_record, "abbreviation"),
        description: required_str(json_record, "description"),
        flavor: required_str(json_record, "flavor"),
        flavor_type: required_str(json_record, "flavor_type"),
        language_code: required_str(json_record, "language"),
        script_direction: required_str(json_record, "language_direction"),
        released: optional_str(&json_record["catalog"]["latest"]["released"]),
        metadata_types: optional_str(&json_record["metadata_type"]),
        topics: match json_record["topics"].as_array() {
            Some(topics) => topics
                .iter()
                .map(|topic| {
                    topic
                        .as_str()
                        .expect("topic in remote repo record is not a string")
                        .to_string()
                })
                .collect(),
            None => Vec::new(),
        },
        book_codes: match json_record["ingredients"].as_array() {
            Some(ingredients) => ingredients
                .iter()
                .filter(|ingredient| {
                    ingredient
                        .as_object()
                        .expect("ingredient in remote repo record is not an object")["exists"]
                        .as_bool()
                        .expect("ingredient 'exists' in remote repo record is not a bool")
                })
                .map(|ingredient| {
                    ingredient["identifier"]
                        .as_str()
                        .expect("ingredient 'identifier' in remote repo record is not a string")
                        .to_uppercase()
                })
                .collect(),
            None => Vec::new(),
        },
        parent_clone_url: optional_str(&json_record["parent"]["html_url"]),
        owner: match json_record["owner"].as_object() {
            Some(ob) => match ob["login"].as_str() {
                Some (s) => Some(s.to_string()),
                None => None
            },
            None => None
        }
    }
}

/// Maps an array of repo records from a Gitea server's JSON response to our own RemoteRepoRecords
pub(crate) fn remote_repo_records_from_json(json_records: &Value) -> Vec<RemoteRepoRecord> {
    json_records
        .as_array()
        .expect("remote repo records are not an array")
        .iter()
        .map(remote_repo_record_from_json)
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn record() -> Value {
        json!({
            "name": "fr_psle", "title": "T", "abbreviation": "psle", "description": "D",
            "flavor": "textTranslation", "flavor_type": "scripture",
            "language": "fr", "language_direction": "ltr",
            "catalog": {"latest": {"released": "2024-11-15T11:06:59Z"}},
            "topics": ["tc-ready"],
            "ingredients": [
                {"identifier": "gen", "exists": true},
                {"identifier": "exo", "exists": false}
            ],
            "parent": {"html_url": "https://example.org/x"}
        })
    }

    #[test]
    fn maps_full_record() {
        let r = remote_repo_record_from_json(&record());
        assert_eq!(r.language_code, "fr");
        assert_eq!(r.released, "2024-11-15T11:06:59Z");
        assert_eq!(r.book_codes, vec!["GEN"]);
        assert_eq!(r.topics, vec!["tc-ready"]);
        assert_eq!(r.parent_clone_url, "https://example.org/x");
    }

    #[test]
    fn optional_fields_default_to_empty() {
        let mut j = record();
        for k in ["catalog", "topics", "ingredients", "parent"] {
            j.as_object_mut().unwrap().remove(k);
        }
        let r = remote_repo_record_from_json(&j);
        assert_eq!(r.released, "");
        assert!(r.topics.is_empty() && r.book_codes.is_empty());
        assert_eq!(r.parent_clone_url, "");
    }

    #[test]
    #[should_panic(expected = "field 'name'")]
    fn missing_required_field_panics_with_clue() {
        let mut j = record();
        j.as_object_mut().unwrap().remove("name");
        remote_repo_record_from_json(&j);
    }
}
