use serde_json::Value;
use std::fs::{File, create_dir_all};
use std::io::BufReader;
use std::path::absolute;
use copy_dir::copy_dir;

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
    create_dir_all(&destination_path_parent).expect("create_dir_all in copy_repo");
    match copy_dir(&repo_path, &destination_path) {
        Ok(_) => {},
        Err(e) => panic!("copy_repo from '{}' to '{}': {}", &repo_path, &destination_path, e)
    };
}