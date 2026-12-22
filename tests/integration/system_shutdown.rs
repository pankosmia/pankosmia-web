use crate::common::make_test_conf;

use pankosmia_web::rocket as my_rocket;
use rocket::config::Shutdown;
use rocket::Config;
use serde_json::Value;
use serial_test::serial;
use std::net::TcpListener;
use std::time::{Duration, Instant};

fn free_port() -> u16 {
    TcpListener::bind("127.0.0.1:0")
        .expect("bind to free port")
        .local_addr()
        .unwrap()
        .port()
}

fn wait_until(timeout: Duration, what: &str, mut condition: impl FnMut() -> bool) {
    let deadline = Instant::now() + timeout;
    while !condition() {
        assert!(Instant::now() < deadline, "timed out waiting for {}", what);
        std::thread::sleep(Duration::from_millis(50));
    }
}

fn version_is_ok(base_url: &str) -> bool {
    ureq::get(format!("{}/api/version", base_url)).call().is_ok()
}

#[test]
#[serial]
fn shutdown_stops_the_server() {
    let port = free_port();
    let base_url = format!("http://127.0.0.1:{}", port);

    // Zero grace and mercy keep the test fast; no signal handlers in the test process
    let config = Config {
        address: "127.0.0.1".parse().unwrap(),
        port,
        log_level: rocket::config::LogLevel::Off,
        shutdown: Shutdown {
            ctrlc: false,
            grace: 0,
            mercy: 0,
            ..Shutdown::default()
        },
        ..Config::default()
    };
    let rocket = my_rocket(make_test_conf()).configure(config);
    let server = std::thread::spawn(move || {
        rocket::execute(async move { rocket.launch().await.map(|_| ()) })
    });

    wait_until(Duration::from_secs(10), "server to come online", || {
        version_is_ok(&base_url)
    });

    let mut response = ureq::post(format!("{}/api/system/shutdown", base_url))
        .send_empty()
        .expect("shutdown request");
    assert_eq!(response.status(), 200);
    let body: Value = response.body_mut().read_json().expect("shutdown body as json");
    assert_eq!(body["is_good"], true);

    wait_until(Duration::from_secs(10), "server to go offline", || {
        !version_is_ok(&base_url)
    });
    server
        .join()
        .expect("server thread")
        .expect("server launch result");
}
