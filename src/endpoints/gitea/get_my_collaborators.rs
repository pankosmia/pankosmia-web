use crate::static_vars::NET_IS_ENABLED;
use crate::structs::AppSettings;
use crate::utils::response::{
    not_ok_augmented_i18n_json_response, not_ok_augmented_offline_json_response,
    not_ok_augmented_unknown_endpoint_name_json_response, ok_json_response,
};
use rocket::http::{ContentType, Status};
use rocket::response::status;
use rocket::{get, State};
use std::sync::atomic::Ordering;

/// *`/my-collaborators/<proxy>/<organization>/<project>`*
///
/// Typically mounted as **`/api/gitea/my-collaborators/<proxy>/<organization>/<project>`**
///
/// Returns an array containing the current selected UI languages.
///
/// `[{"id": 12345, "login": "Martine Dupont"}]`
#[get("/my-collaborators/<proxy>/<organization>/<project>")]
pub fn get_my_collaborators(
    state: &State<AppSettings>,
    proxy: String,
    organization: String,
    project: String,
) -> status::Custom<(ContentType, String)> {
    // Require Net
    if !NET_IS_ENABLED.load(Ordering::Relaxed) {
        return not_ok_augmented_offline_json_response(state);
    }
    // Proxy must exist
    if !state.gitea_endpoints.contains_key(&proxy) {
        return not_ok_augmented_unknown_endpoint_name_json_response(
            state,
            Status::BadRequest,
            vec![proxy.to_string()],
        );
    }
    // There must be a code for the proxy
    let auth_tokens = state.auth_tokens.lock().unwrap().clone();
    if auth_tokens.contains_key(&proxy) {
        // We have a code
        let code = &auth_tokens[&proxy];
        let collab_url = format!(
            "{}/repos-collaborators?organisation_name={}&project_name={}&client_code={}",
            state.gitea_endpoints[&proxy].clone(),
            &organization,
            &project,
            code
        );
        match ureq::get(collab_url.as_str()).call() {
            Ok(r) => ok_json_response(r.into_body().read_to_string().unwrap()),
            Err(e) => not_ok_augmented_i18n_json_response(
                state,
                Status::BadGateway,
                "gitea",
                "proxy_error",
                vec![proxy.to_string(), e.to_string()],
            ),
        }
    } else {
        not_ok_augmented_i18n_json_response(
            state,
            Status::BadRequest,
            "gitea",
            "proxy_record_not_found",
            vec![proxy.to_string()],
        )
    }
}
