use crate::common::{json_body, make_test_conf};

use pankosmia_web::rocket as my_rocket;
use rocket::http::Status;
use rocket::local::blocking::Client;
use serde_json::Value;
use serial_test::serial;
use std::time::{Duration, Instant};

const LOG_PATH: &str = "./test_data/working/test_log.txt";

fn client_with_log_path(log_path: &str) -> Client {
    let mut conf = make_test_conf();
    conf["log_path"] = Value::String(log_path.to_string());
    Client::tracked(my_rocket(conf)).unwrap()
}

#[test]
#[serial]
fn log_returns_error_when_no_log_file_configured() {
    let client = client_with_log_path("");
    let response = client.get("/api/system/log").dispatch();
    assert_eq!(response.status(), Status::NotFound);
    assert_eq!(json_body(response)["is_good"], false);
}

#[test]
#[serial]
fn log_returns_log_data_when_log_file_configured() {
    let client = client_with_log_path(LOG_PATH);
    // The log is written asynchronously, so make a request and wait for it to appear
    client.get("/api/version").dispatch();
    let deadline = Instant::now() + Duration::from_secs(5);
    loop {
        let response = client.get("/api/system/log").dispatch();
        assert_eq!(response.status(), Status::Ok);
        let log = response.into_string().expect("log as string");
        if log.contains("/api/version") {
            break;
        }
        assert!(Instant::now() < deadline, "request not logged in time: {}", log);
        std::thread::sleep(Duration::from_millis(50));
    }
}
