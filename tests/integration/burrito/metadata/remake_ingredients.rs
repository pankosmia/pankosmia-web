use crate::common::{
    md5_hex, copy_repo, ingredient_md5_on_disk, json_body, make_client, post_ingredient_bytes, post_ingredient_delete, post_ingredient_raw, get_raw_metadata, get_paths,
    read_test_file, working_ingredient_path,
};
use rocket::http::{ContentType, Status};
use rocket::local::blocking::Client;
use serde_json::{Value, json};
use serial_test::serial;
use std::collections::BTreeSet;

fn repo_path(abbr: &str) -> String {
    format!("_local_/_local_/{}", abbr)
}

fn new_repo(client: &Client, endpoint: &str, body: Value) {
    let response = client
        .post(format!("/api/git/{}", endpoint))
        .header(ContentType::JSON)
        .body(body.to_string())
        .dispatch();
    assert_eq!(response.status(), Status::Ok, "{}", endpoint);
}

fn remake_url(abbr: &str) -> String {
    format!("/api/burrito/metadata/remake-ingredients/{}", repo_path(abbr))
}

fn delete_ingredient(client: &Client, abbr: &str, ipath: &str) {
    let response = post_ingredient_delete(client, &repo_path(abbr), ipath, "&no_bak");
    assert_eq!(response.status(), Status::Ok, "delete {}", ipath);
}

fn add_ingredient(client: &Client, abbr: &str, ipath: &str, text: &str) {
    let response = post_ingredient_raw(client, &repo_path(abbr), ipath, text, "");
    assert_eq!(response.status(), Status::Ok, "add {}", ipath);
}

/// Ingredient paths in the metadata, as "ingredients/..." keys
fn ingredient_keys(metadata: &Value) -> BTreeSet<String> {
    metadata["ingredients"]
        .as_object()
        .expect("ingredients as object")
        .keys()
        .cloned()
        .collect()
}

/// Calls remake-ingredients and checks that the metadata ingredients now match the files on disk
/// and that nothing outside ingredients and currentScope changed. Returns the new metadata.
fn remake_and_check(client: &Client, abbr: &str) -> Value {
    let before = get_raw_metadata(client, &repo_path(abbr));
    let response = client.post(remake_url(abbr)).dispatch();
    assert_eq!(response.status(), Status::Ok);
    let after = get_raw_metadata(client, &repo_path(abbr));

    // Everything except ingredients and currentScope is untouched
    let strip = |m: &Value| {
        let mut m = m.clone();
        m.as_object_mut().unwrap().remove("ingredients");
        m["type"]["flavorType"]
            .as_object_mut()
            .unwrap()
            .remove("currentScope");
        m
    };
    assert_eq!(strip(&after), strip(&before));

    // Ingredients are the files on disk, without .bak or hidden files
    let (_, paths) = get_paths(client, &repo_path(abbr));
    let expected: BTreeSet<String> = paths
        .as_array()
        .unwrap()
        .iter()
        .map(|p| format!("ingredients/{}", p.as_str().unwrap()))
        .collect();
    assert_eq!(ingredient_keys(&after), expected);
    for key in &expected {
        let ingredient = &after["ingredients"][key];
        let ipath = key.strip_prefix("ingredients/").unwrap();
        let bytes = std::fs::read(working_ingredient_path(&repo_path(abbr), ipath)).unwrap();
        assert_eq!(ingredient["checksum"]["md5"], md5_hex(&bytes), "{}", key);
        assert_eq!(ingredient["size"], bytes.len(), "{}", key);
    }
    after
}

fn scripture_form(abbr: &str) -> Value {
    json!({
        "content_name": "Test", "content_abbr": abbr, "copyright": "© Me",
        "content_language_code": "fr", "add_book": true, "book_code": "GEN",
        "book_title": "Genèse", "book_abbr": "Gn", "add_cv": false,
        "versification": "eng", "script_direction": "ltr"
    })
}

#[test]
#[serial]
fn remake_text_translation() {
    let client = make_client();
    new_repo(&client, "new-text-translation", scripture_form("TT"));
    let initial = get_raw_metadata(&client, &repo_path("TT"));
    assert_eq!(initial["type"]["flavorType"]["currentScope"], json!({"GEN": []}));

    // Swap GEN for EXO and NUM, and leave a .bak file behind
    delete_ingredient(&client, "TT", "GEN.usfm");
    add_ingredient(&client, "TT", "EXO.usfm", "\\id EXO\n");
    add_ingredient(&client, "TT", "EXO.usfm", "\\id EXO\n\\c 1\n");
    add_ingredient(&client, "TT", "NUM.usfm", "\\id NUM\n");
    add_ingredient(&client, "TT", "notes/readme.txt", "hello");

    let after = remake_and_check(&client, "TT");
    assert_eq!(
        ingredient_keys(&after),
        BTreeSet::from(
            ["ingredients/EXO.usfm", "ingredients/NUM.usfm", "ingredients/notes/readme.txt", "ingredients/vrs.json"]
                .map(String::from)
        )
    );
    assert_eq!(after["type"]["flavorType"]["currentScope"], json!({"EXO": [], "NUM": []}));
    assert_eq!(after["ingredients"]["ingredients/EXO.usfm"]["scope"], json!({"EXO": []}));
    assert_eq!(after["ingredients"]["ingredients/EXO.usfm"]["mimeType"], "text/plain");
    assert!(after["ingredients"]["ingredients/notes/readme.txt"].get("scope").is_none());
    assert!(!ingredient_keys(&after).iter().any(|k| k.ends_with(".bak")));
}

#[test]
#[serial]
fn remake_bcv_resource() {
    let client = make_client();
    new_repo(
        &client,
        "new-bcv-resource",
        json!({
            "content_name": "Test", "content_abbr": "TN", "copyright": "© Me", "tsv_type": "tn",
            "content_language_code": "fr", "add_book": true, "book_code": "GEN",
            "book_title": "Genèse", "book_abbr": "Gn", "versification": "eng",
            "script_direction": "ltr"
        }),
    );
    assert_eq!(
        get_raw_metadata(&client, &repo_path("TN"))["type"]["flavorType"]["currentScope"],
        json!({"GEN": []})
    );

    delete_ingredient(&client, "TN", "GEN.tsv");
    add_ingredient(&client, "TN", "RUT.tsv", "Reference\tID\n");
    add_ingredient(&client, "TN", "JON.tsv", "Reference\tID\n");

    let after = remake_and_check(&client, "TN");
    assert_eq!(
        ingredient_keys(&after),
        BTreeSet::from(
            ["ingredients/JON.tsv", "ingredients/RUT.tsv", "ingredients/vrs.json"].map(String::from)
        )
    );
    assert_eq!(after["type"]["flavorType"]["currentScope"], json!({"JON": [], "RUT": []}));
    assert_eq!(
        after["ingredients"]["ingredients/RUT.tsv"]["mimeType"],
        "text/tab-separated-values"
    );
}

#[test]
#[serial]
fn remake_audio_translation_needs_a_plan() {
    let client = make_client();
    new_repo(
        &client,
        "new-audio-translation",
        json!({
            "content_name": "Test", "content_abbr": "TA", "copyright": "© Me",
            "content_language_code": "fr", "versification": "eng", "script_direction": "ltr"
        }),
    );

    // A new audio translation has no plan.json, and for this flavor scope comes from the plan
    let response = client.post(remake_url("TA")).dispatch();
    assert_eq!(response.status(), Status::InternalServerError);
    assert_eq!(json_body(response)["reason_key"], "translation_plan_load_error");

    // Add a plan and some audio, and remake
    let plan = json!({"sections": [{"bookCode": "MRK"}, {"bookCode": "ACT"}]});
    add_ingredient(&client, "TA", "plan.json", &plan.to_string());
    let mp3 = read_test_file("test_audio_v1.mp3");
    assert_eq!(
        post_ingredient_bytes(&client, &repo_path("TA"), "audio/MRK/1.mp3", &mp3).status(),
        Status::Ok
    );
    let after = remake_and_check(&client, "TA");
    assert_eq!(
        ingredient_keys(&after),
        BTreeSet::from(
            ["ingredients/audio/MRK/1.mp3", "ingredients/plan.json", "ingredients/vrs.json"].map(String::from)
        )
    );
    assert_eq!(after["type"]["flavorType"]["currentScope"], json!({"ACT": [], "MRK": []}));
    assert_eq!(after["ingredients"]["ingredients/audio/MRK/1.mp3"]["mimeType"], "audio/mpeg");
    assert_eq!(
        after["ingredients"]["ingredients/audio/MRK/1.mp3"]["checksum"]["md5"],
        md5_hex(&mp3)
    );

    // Changing the plan changes the scope; removing audio removes the ingredient
    let plan = json!({"sections": [{"bookCode": "ROM"}]});
    add_ingredient(&client, "TA", "plan.json", &plan.to_string());
    delete_ingredient(&client, "TA", "audio/MRK/1.mp3");
    let after = remake_and_check(&client, "TA");
    assert_eq!(after["type"]["flavorType"]["currentScope"], json!({"ROM": []}));
    assert!(!ingredient_keys(&after).contains("ingredients/audio/MRK/1.mp3"));
}

fn audio_translation_body(plan: Option<String>) -> Value {
    let mut body = json!({
        "content_name": "Test", "content_abbr": "TA", "copyright": "© Me",
        "content_language_code": "fr", "versification": "eng", "script_direction": "ltr"
    });
    if let Some(p) = plan {
        body["plan"] = json!(p);
    }
    body
}

fn johns_plan() -> String {
    String::from_utf8(read_test_file("translation_plan_johns.json")).expect("plan as string")
}

#[test]
#[serial]
fn remake_audio_translation_after_adding_plan_ingredient() {
    let client = make_client();
    new_repo(&client, "new-audio-translation", audio_translation_body(None));
    add_ingredient(&client, "TA", "plan.json", &johns_plan());
    let after = remake_and_check(&client, "TA");
    assert_eq!(after["type"]["flavorType"]["currentScope"], json!({"1JN": [], "2JN": [], "3JN": []}));
    assert_eq!(
        ingredient_keys(&after),
        BTreeSet::from(["ingredients/plan.json", "ingredients/vrs.json"].map(String::from))
    );
}

#[test]
#[serial]
fn new_audio_translation_with_plan_has_matching_ingredients() {
    let client = make_client();
    new_repo(&client, "new-audio-translation", audio_translation_body(Some(johns_plan())));
    let before = get_raw_metadata(&client, &repo_path("TA"));
    assert_eq!(
        ingredient_keys(&before),
        BTreeSet::from(["ingredients/plan.json", "ingredients/vrs.json"].map(String::from))
    );
    assert_eq!(before["type"]["flavorType"]["currentScope"], json!({"1JN": [], "2JN": [], "3JN": []}));
    let after = remake_and_check(&client, "TA");
    assert_eq!(after["ingredients"], before["ingredients"]);
}

#[test]
#[serial]
fn new_audio_translation_without_plan_indexes_vrs() {
    let client = make_client();
    new_repo(&client, "new-audio-translation", audio_translation_body(None));
    let md = get_raw_metadata(&client, &repo_path("TA"));
    assert_eq!(ingredient_keys(&md), BTreeSet::from(["ingredients/vrs.json".to_string()]));
}

#[test]
#[serial]
fn remake_translation_plan() {
    let client = make_client();
    new_repo(
        &client,
        "new-translation-plan-resource",
        json!({
            "content_name": "Test", "content_abbr": "TP", "copyright": "© Me",
            "content_language_code": "fr", "versification": "eng", "script_direction": "ltr"
        }),
    );
    assert_eq!(get_raw_metadata(&client, &repo_path("TP"))["type"]["flavorType"]["currentScope"], json!({}));
    let old_md5 = get_raw_metadata(&client, &repo_path("TP"))["ingredients"]["ingredients/plan.json"]["checksum"]["md5"].clone();

    let plan = json!({"sections": [{"bookCode": "GEN"}, {"bookCode": "EXO"}, {"bookCode": "GEN"}]});
    add_ingredient(&client, "TP", "plan.json", &plan.to_string());
    delete_ingredient(&client, "TP", "vrs.json");
    add_ingredient(&client, "TP", "extra.json", "{}");

    let after = remake_and_check(&client, "TP");
    assert_eq!(after["type"]["flavorType"]["currentScope"], json!({"EXO": [], "GEN": []}));
    assert_eq!(
        ingredient_keys(&after),
        BTreeSet::from(["ingredients/extra.json", "ingredients/plan.json"].map(String::from))
    );
    assert_ne!(after["ingredients"]["ingredients/plan.json"]["checksum"]["md5"], old_md5);
    assert_eq!(
        after["ingredients"]["ingredients/plan.json"]["checksum"]["md5"].as_str().map(String::from),
        ingredient_md5_on_disk(&repo_path("TP"), "plan.json")
    );
}

#[test]
#[serial]
fn remake_obs_resource() {
    let client = make_client();
    new_repo(
        &client,
        "new-obs-resource",
        json!({
            "content_name": "Test", "content_abbr": "TO", "copyright": "© Me",
            "content_language_code": "fr"
        }),
    );
    let initial_metadata = get_raw_metadata(&client, &repo_path("TO"));
    let initial = ingredient_keys(&initial_metadata);
    assert!(initial.contains("ingredients/content/01.md"));

    // Remaking an untouched repo gives the template ingredients, with the same keys, sizes and checksums
    let unchanged = remake_and_check(&client, "TO");
    assert_eq!(unchanged["ingredients"], initial_metadata["ingredients"]);
    // The OBS scope is fixed, so remake keeps it
    let scope = &initial_metadata["type"]["flavorType"]["currentScope"];
    assert!(!scope.as_object().expect("scope as object").is_empty());
    assert_eq!(&unchanged["type"]["flavorType"]["currentScope"], scope);

    delete_ingredient(&client, "TO", "content/01.md");
    add_ingredient(&client, "TO", "content/51.md", "# Extra\n");

    let after = remake_and_check(&client, "TO");
    let keys = ingredient_keys(&after);
    assert!(!keys.contains("ingredients/content/01.md"));
    assert!(keys.contains("ingredients/content/51.md"));
    assert!(keys.contains("ingredients/content/02.md"));
    // Remake keys the ingredients by their real path under the repo
    assert!(keys.iter().all(|k| k.starts_with("ingredients/")));
    assert_eq!(keys.len(), initial.len());
}

#[test]
#[serial]
fn remake_print_spec_resource() {
    let client = make_client();
    new_repo(
        &client,
        "new-print-spec-resource",
        json!({
            "content_name": "Test", "content_abbr": "TPS", "copyright": "© Me",
            "content_language_code": "fr", "script_direction": "ltr"
        }),
    );

    delete_ingredient(&client, "TPS", "spec.json");
    add_ingredient(&client, "TPS", "spec2.json", "{}");
    add_ingredient(&client, "TPS", "spec2.json", "{\"a\": 1}");

    let after = remake_and_check(&client, "TPS");
    assert_eq!(
        ingredient_keys(&after),
        BTreeSet::from(["ingredients/spec2.json".to_string()])
    );
    // Peripheral burritos have an optional scope, and an empty one is not schema valid
    assert!(after["type"]["flavorType"].get("currentScope").is_none());
}

#[test]
#[serial]
fn remake_ingredients_errors() {
    let client = make_client();

    // No repo
    assert_eq!(client.post(remake_url("fr_psle")).dispatch().status(), Status::BadRequest);
    // Bad repo path
    let response = client
        .post("/api/burrito/metadata/remake-ingredients/_local_/../fr_psle")
        .dispatch();
    assert_eq!(response.status(), Status::BadRequest);

    // Repo without metadata
    copy_repo("fr_psle", "_local_/_local_");
    std::fs::remove_file(format!(
        "{}/metadata.json",
        crate::common::working_repo_path("_local_/_local_/fr_psle")
    ))
    .unwrap();
    assert_eq!(
        client.post(remake_url("fr_psle")).dispatch().status(),
        Status::InternalServerError
    );
}
