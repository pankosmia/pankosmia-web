use crate::static_vars::NET_IS_ENABLED;
use crate::utils::response::{
    not_ok_gitea_response_not_json_json_response,
    not_ok_gitea_server_read_error_json_response, not_ok_offline_json_response,
    ok_json_response,
};
use crate::structs::AppSettings;
use crate::utils::gitea::remote_repo_records_from_json;
use rocket::{get, State};
use rocket::http::{ContentType, Status};
use rocket::response::status;
use serde_json::Value;
use std::sync::atomic::Ordering;

/// *`GET /user-remote-repos/<gitea_server>/<gitea_org>`*
///
/// Typically mounted as **`/api/gitea/user-remote-repos/<gitea_server>/<gitea_org>`**
///
/// Returns an object containing repo info for a given gitea user.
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
///   }
/// ]
/// ```

#[get("/user-remote-repos/<gitea_server>/<gitea_user>")]
pub fn gitea_user_remote_repos(
    state: &State<AppSettings>,
    gitea_server: &str,
    gitea_user: &str,
) -> status::Custom<(ContentType, String)> {
    if !NET_IS_ENABLED.load(Ordering::Relaxed) {
        return not_ok_offline_json_response(state);
    }
    let gitea_path = format!("https://{}/api/v1/users/{}/repos?limit=300", gitea_server, gitea_user);
    match ureq::get(gitea_path.as_str()).call() {
        Ok(r) => match r.into_body().read_json::<Value>() {
            Ok(j) => {
                let records = remote_repo_records_from_json(&j);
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
