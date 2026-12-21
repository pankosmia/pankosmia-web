use crate::static_vars::NET_IS_ENABLED;
use crate::structs::AppSettings;
use crate::utils::gitea::remote_repo_records_from_json;
use crate::utils::response::{
    not_ok_gitea_response_not_json_json_response, not_ok_gitea_server_read_error_json_response,
    not_ok_gitea_remote_not_ok_json_response, not_ok_offline_json_response, ok_json_response,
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
                    return not_ok_gitea_remote_not_ok_json_response(state);
                };
                let records = remote_repo_records_from_json(&response_object["data"]);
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
