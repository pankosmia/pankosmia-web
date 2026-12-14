use crate::common::{copy_repo, make_test_conf};
use pankosmia_web::rocket as my_rocket;
use rocket::http::{ContentType, Status};
use rocket::local::blocking::Client;
use serial_test::serial;

#[test]
#[serial]
fn pull_with_conflict() {
    let conf = make_test_conf();
    let client = Client::tracked(my_rocket(conf)).unwrap();
    copy_repo("testVM1", "_local_/_local_");
    copy_repo("testVM2", "_local_/_local_");

    // Add updates remote to testVM1
    let updates_path =
        std::path::absolute("./test_data/working/pankosmia_repos/_local_/_local_/testVM2")
            .unwrap()
            .into_string()
            .unwrap();
    client
        .post(format!(
            "/api/git/remote/add/_local_/_local_/testVM1?remote_name=updates&remote_url=file://{}",
            updates_path
        ))
        .dispatch();

    // Try to pull testVM2 to testVM1 - conflict
    let mut response = client
        .post("/api/git/pull-repo/updates/_local_/_local_/testVM1")
        .dispatch();
    assert_eq!(response.status(), Status::Ok);
    assert_eq!(response.content_type(), Some(ContentType::JSON));
    let mut response_string = response.into_string().expect("pull response as string");
    let mut response_json =
        serde_json::from_str::<serde_json::Value>(&response_string).expect("pull response as json");
    assert_eq!(response_json["has_conflicts"].as_bool().unwrap(), true);

    // Check status of repo with conflicts
    response = client
        .get("/api/git/status/_local_/_local_/testVM1")
        .dispatch();
    assert_eq!(response.status(), Status::Ok);
    assert_eq!(response.content_type(), Some(ContentType::JSON));
    response_string = response.into_string().expect("status response as string");
    response_json = serde_json::from_str::<serde_json::Value>(&response_string)
        .expect("status response as json");
    let response_array = response_json.as_array().expect("status as array");
    let first_response_element = response_array[0]
        .as_object()
        .expect("first status element as object");
    assert_eq!(
        first_response_element["path"]
            .as_str()
            .expect("status path as str"),
        "ingredients/TIT.usfm"
    );
    assert_eq!(
        first_response_element["change_type"]
            .as_str()
            .expect("status change_type as str"),
        "conflicted"
    );
}
