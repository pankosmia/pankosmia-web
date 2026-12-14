use copy_dir::copy_dir;
use pankosmia_web::rocket as my_rocket;
use rocket::http::{ContentType, Status};
use rocket::local::blocking::{Client, LocalResponse};
use serde_json::Value;
use std::fs::{File, create_dir_all};
use std::io::BufReader;
use std::path::{Path, absolute};

pub(crate) fn make_test_conf() -> Value {
    let conf_path = absolute("./test_data/test_config.json").unwrap();
    let file = match File::open(&conf_path) {
        Ok(f) => f,
        Err(e) => {
            panic!("Could not open conf file {:?}: {}", &conf_path, e);
        }
    };
    let reader = BufReader::new(file);
    let conf_json = serde_json::from_reader(reader).unwrap();
    conf_json
}

pub(crate) fn copy_repo(repo_name: &str, dest_parent: &str) -> () {
    let repo_path = format!("./test_data/sources/repos/{}", &repo_name);
    let destination_path_parent = format!("./test_data/working/pankosmia_repos/{}", &dest_parent);
    let destination_path = format!("{}/{}", &destination_path_parent, &repo_name);

    // Maybe create parent dirs
    create_dir_all(&destination_path_parent).expect("create_dir_all in copy_repo");

    // Copy repo
    match copy_dir(&repo_path, &destination_path) {
        Ok(_) => {}
        Err(e) => panic!(
            "copy_repo from '{}' to '{}': {}",
            &repo_path, &destination_path, e
        ),
    };

    // If _git directory exists, change it to .git (workaround to avoid nested repo confusion)
    let protogit_path = format!("{}/{}", &destination_path, "_git");
    if Path::new(&protogit_path).exists() {
        let git_path = format!("{}/{}", &destination_path, ".git");
        match std::fs::rename(&protogit_path, &git_path) {
            Ok(_) => {}
            Err(e) => panic!(
                "rename of _git to .git in copy_repo from '{}' to '{}': {}",
                &repo_path, &destination_path, e
            ),
        };
    }
}

pub(crate) fn make_client() -> Client {
    Client::tracked(my_rocket(make_test_conf())).unwrap()
}

pub(crate) fn json_body(response: LocalResponse) -> Value {
    let response_string = response.into_string().expect("response as string");
    serde_json::from_str::<Value>(&response_string).expect("response as json")
}

/// Absolute path of a repo in the test working dir, eg "_local_/_local_/fr_psle"
pub(crate) fn working_repo_path(repo_path: &str) -> String {
    absolute(format!("./test_data/working/pankosmia_repos/{}", repo_path))
        .unwrap()
        .into_os_string()
        .into_string()
        .unwrap()
}

/// GET git status for repo_path, eg "_local_/_local_/fr_psle"
pub(crate) fn repo_status(client: &Client, repo_path: &str) -> Value {
    let response = client
        .get(format!("/api/git/status/{}", repo_path))
        .dispatch();
    assert_eq!(response.status(), Status::Ok);
    assert_eq!(response.content_type(), Some(ContentType::JSON));
    json_body(response)
}

/// GET git remotes for repo_path, eg "_local_/_local_/fr_psle"
pub(crate) fn repo_remotes(client: &Client, repo_path: &str) -> Vec<Value> {
    let response = client
        .get(format!("/api/git/remotes/{}", repo_path))
        .dispatch();
    assert_eq!(response.status(), Status::Ok);
    json_body(response)["payload"]["remotes"]
        .as_array()
        .expect("remotes as array")
        .clone()
}

/// POST a new remote for repo_path, eg "_local_/_local_/fr_psle"
pub(crate) fn add_remote(client: &Client, repo_path: &str, remote_name: &str, remote_url: &str) {
    let response = client
        .post(format!(
            "/api/git/remote/add/{}?remote_name={}&remote_url={}",
            repo_path, remote_name, remote_url
        ))
        .dispatch();
    assert_eq!(response.status(), Status::Ok);
}
