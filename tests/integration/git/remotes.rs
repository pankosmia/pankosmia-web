use crate::common::{copy_repo, make_test_conf};
use pankosmia_web::rocket as my_rocket;
use rocket::http::Status;
use rocket::local::blocking::Client;
use serial_test::serial;

#[test]
#[serial]
fn remote() {
    let conf = make_test_conf();
    let client = Client::tracked(my_rocket(conf)).unwrap();
    copy_repo("fr_psle", "_local_/_local_");

    // No remotes
    let mut response = client.get("/api/git/remotes/_local_/_local_/fr_psle").dispatch();
    assert_eq!(response.status(), Status::Ok);
    let mut response_string = response.into_string().expect("remote 1 response as string");
    let mut response_json = serde_json::from_str::<serde_json::Value>(&response_string)
        .expect("get remote 1 response as json");
    let response_object = response_json.as_object().expect("get remote 1 as array");
    let response_payload_object = response_object["payload"].as_object().expect("remote 1 payload");
    let response_remote_array = response_payload_object["remotes"].as_array().expect("remote 1 remote");
    assert_eq!(response_remote_array.len(), 0);

    // Add a remote
    let remote_path =
        std::path::absolute("./test_data/working/pankosmia_repos/_local_/_local_/fr_psle")
            .unwrap()
            .into_string()
            .unwrap();
    response = client
        .post(format!(
            "/api/git/remote/add/_local_/_local_/fr_psle?remote_name=foo&remote_url=file://{}",
            &remote_path
        ))
        .dispatch();
    assert_eq!(response.status(), Status::Ok);

    // 1 remote
    response = client.get("/api/git/remotes/_local_/_local_/fr_psle").dispatch();
    assert_eq!(response.status(), Status::Ok);
    response_string = response.into_string().expect("remote 2 response as string");
    response_json = serde_json::from_str::<serde_json::Value>(&response_string)
        .expect("get remote 1 response as json");
    let response_object = response_json.as_object().expect("get remote 2 as array");
    let response_payload_object = response_object["payload"].as_object().expect("remote 2 payload");
    let response_remote_array = response_payload_object["remotes"].as_array().expect("remote 2 remote");
    assert_eq!(response_remote_array.len(), 1);
    let first_remote_object = response_remote_array[0].as_object().expect("first remote object");
    assert_eq!(first_remote_object["name"].as_str().expect("remote name"), "foo");
    assert_eq!(first_remote_object["url"].as_str().expect("remote url"), format!("file://{}", &remote_path));   
}
