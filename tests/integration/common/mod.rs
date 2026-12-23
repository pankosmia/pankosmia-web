use copy_dir::copy_dir;
use pankosmia_web::rocket as my_rocket;

use rocket::local::blocking::{Client, LocalResponse};
use serde_json::Value;
use std::fs::{File, create_dir_all};
use std::io::BufReader;
use std::path::{Path, absolute};

mod ffmpeg;
mod git;
mod ingredients;
mod metadata;
mod zip;

pub(crate) use ffmpeg::*;
pub(crate) use git::*;
pub(crate) use ingredients::*;
pub(crate) use metadata::*;
pub(crate) use zip::*;

pub(crate) const FR_PSLE: &str = "_local_/_local_/fr_psle";
pub(crate) const FR_OBS: &str = "_local_/_local_/fr_obs";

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

/// Copy a generated badly-formed burrito (see test_data/generate_bad_burritos.py) into _local_/_local_
pub(crate) fn copy_bad_burrito(name: &str) -> () {
    let repo_path = format!("./test_data/resources/bad_burritos/{}", &name);
    let destination_path_parent = "./test_data/working/pankosmia_repos/_local_/_local_";
    create_dir_all(destination_path_parent).expect("create_dir_all in copy_bad_burrito");
    copy_dir(&repo_path, format!("{}/{}", destination_path_parent, name))
        .expect("copy_dir in copy_bad_burrito");
}

pub(crate) fn make_client() -> Client {
    Client::tracked(my_rocket(make_test_conf())).unwrap()
}

/// A client on the existing working dir, ie as if the server had restarted
pub(crate) fn restarted_client() -> Client {
    let mut conf = make_test_conf();
    conf["delete_working_dir"] = Value::Bool(false);
    Client::tracked(my_rocket(conf)).unwrap()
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

/// The app_state.json file in the test working dir
pub(crate) fn read_app_state_file() -> Value {
    let file = File::open("./test_data/working/app_state.json").expect("open app_state.json");
    serde_json::from_reader(BufReader::new(file)).expect("app_state.json as json")
}

/// The user_settings.json file in the test working dir
pub(crate) fn read_user_settings_file() -> Value {
    let file = File::open("./test_data/working/user_settings.json").expect("open user_settings.json");
    serde_json::from_reader(BufReader::new(file)).expect("user_settings.json as json")
}
