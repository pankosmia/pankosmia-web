use crate::static_vars::NET_IS_ENABLED;
use crate::structs::{AppSettings, RemoteRepoRecord};
use crate::utils::response::{
    not_ok_gitea_response_not_json_json_response, not_ok_gitea_server_read_error_json_response,
    not_ok_json_response, not_ok_offline_json_response, ok_json_response,
};
use rocket::http::{ContentType, Status};
use rocket::response::status;
use rocket::{State, get};
use serde_json::Value;
use std::sync::atomic::Ordering;
use urlencoding::encode;

/// *`GET /remote-repo-search/<gitea_server>?<query>`*
///
/// Typically mounted as **`/api/gitea//remote-repo-search/<gitea_server>?<query>`**
///
/// Returns an array containing repo info for a given text search.
///
/// ```text
/// [
///   {
///     "name": "fr_psle",
///     "abbreviation": "psle",
///     "description": "Une traduction littéralement plus simple",
///     "flavor": "textTranslation",
///     "flavor_type": "scripture",
///     "language_code": "fr",
///     "script_direction": "ltr",
///     "released": "2024-11-15T11:06:59Z",
///   },
///   ...
/// ]
/// ```

#[get("/remote-repo-search/<gitea_server>?<query>&<tcready>")]
pub fn gitea_remote_repo_search(
    state: &State<AppSettings>,
    gitea_server: &str,
    query: &str,
    tcready: Option<bool>,
) -> status::Custom<(ContentType, String)> {
    if !NET_IS_ENABLED.load(Ordering::Relaxed) {
        return not_ok_offline_json_response(state);
    }
    let encoded_query: std::borrow::Cow<'_, str> = encode(query);
    let gitea_path = format!(
        "https://{}/api/v1/repos/search?q={}{}&limit=100&page=1&sort=stars&order=desc",
        gitea_server,
        encoded_query,
        match tcready.unwrap_or(false) {
            true => "&topic=tc-ready",
            _ => "",
        }
    );
    match ureq::get(gitea_path.as_str()).call() {
        Ok(r) => match r.into_body().read_json::<Value>() {
            Ok(j) => {
                let response_object = j.as_object().expect("response as object");
                let response_ok = response_object["ok"]
                    .as_bool()
                    .expect("response ok as bool");
                if !response_ok {
                    return not_ok_json_response(
                        Status::BadGateway,
                        "Not ok response from remote server".to_string(),
                    );
                };
                let mut records: Vec<RemoteRepoRecord> = Vec::new();
                for json_record in response_object["data"]
                    .as_array()
                    .expect("Remote response data is not array")
                {
                    let latest = &json_record["catalog"]["latest"];
                    records.push(RemoteRepoRecord {
                        name: json_record["name"].as_str().unwrap().to_string(),
                        title: json_record["title"].as_str().unwrap().to_string(),
                        abbreviation: json_record["abbreviation"].as_str().unwrap().to_string(),
                        description: json_record["description"].as_str().unwrap().to_string(),
                        flavor: json_record["flavor"].as_str().unwrap().to_string(),
                        flavor_type: json_record["flavor_type"].as_str().unwrap().to_string(),
                        language_code: json_record["language"].as_str().unwrap().to_string(),
                        script_direction: json_record["language_direction"]
                            .as_str()
                            .unwrap()
                            .to_string(),
                        released: match latest["released"].as_str() {
                            Some(s) => s.to_string(),
                            _ => "".to_string(),
                        },
                        metadata_types: match json_record["metadata_type"].as_str() {
                            Some(s) => s.to_string(),
                            None => "".to_string(),
                        },
                        topics: match json_record["topics"].as_array() {
                            Some(s) => s
                                .to_vec()
                                .into_iter()
                                .map(|e: Value| -> String {
                                    e.as_str().expect("topics as str").to_string()
                                })
                                .collect(),
                            None => Vec::new(),
                        },
                        book_codes: match json_record["ingredients"].as_array() {
                            Some(s) => s
                                .to_vec()
                                .into_iter()
                                .filter(|e| {
                                    e.as_object().expect("object in ingredients filter")["exists"]
                                        .as_bool()
                                        .expect("exists bool")
                                })
                                .map(|e: Value| -> String {
                                    e.as_object().expect("object in ingredients")["identifier"]
                                        .as_str()
                                        .expect("identifier to str")
                                        .to_string()
                                        .to_uppercase()
                                })
                                .collect(),
                            None => Vec::new(),
                        },
                        parent_clone_url: match json_record["parent"].as_object() {
                            Some(ob1) => match ob1["html_url"].as_str() {
                                Some(s) => s.to_string(),
                                _ => "".to_string(),
                            },
                            _ => "".to_string(),
                        },
                    });
                }
                ok_json_response(serde_json::to_string(&records).unwrap())
            }
            Err(e) => not_ok_gitea_response_not_json_json_response(
                state,
                Status::BadRequest,
                vec![e.to_string()],
            ),
        },
        Err(e) => not_ok_gitea_server_read_error_json_response(
            state,
            Status::BadGateway,
            vec![e.to_string()],
        ),
    }
}
