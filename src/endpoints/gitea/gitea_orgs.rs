use crate::static_vars::NET_IS_ENABLED;
use crate::structs::AppSettings;
use crate::utils::response::{
    not_ok_gitea_response_not_json_json_response,
    not_ok_gitea_server_read_error_json_response, not_ok_offline_json_response,
    ok_json_response,
};
use rocket::{get, State};
use rocket::http::{ContentType, Status};
use rocket::response::status;
use serde_json::Value;
use std::sync::atomic::Ordering;

/// *`GET /orgs/gitea_server`*
///
/// Typically mounted as **`/api/gitea/orgs/<gitea_server>`**
///
/// Returns an array of zero or more orgs.
///
/// ```text
/// [
///     "unfoldingWord",
///     "worldview"
/// ]
/// ```

#[get("/orgs/<gitea_server>")]
pub fn gitea_orgs(
    state: &State<AppSettings>,
    gitea_server: &str
) -> status::Custom<(ContentType, String)> {
    if !NET_IS_ENABLED.load(Ordering::Relaxed) {
        return not_ok_offline_json_response(state);
    }
    let gitea_path = format!(
        "https://{}/api/v1/orgs?limit=1000",
        gitea_server
    );
    match ureq::get(gitea_path.as_str()).call() {
        Ok(r) => match r.into_body().read_json::<Value>() {
            Ok(j) => {
                let response_data = j.as_array().expect("response array");
                let return_data: Vec<Value> = response_data
                    .iter()
                    .map(|org| -> Value {
                        org["name"].clone()
                    })
                    .collect();
                ok_json_response(serde_json::to_string(&return_data).unwrap())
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
