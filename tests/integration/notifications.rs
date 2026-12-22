use crate::common::make_test_conf;

use pankosmia_web::rocket as my_rocket;
use rocket::http::Status;
use rocket::local::asynchronous::{Client, LocalResponse};
use rocket::tokio::io::AsyncReadExt;
use rocket::tokio::time::{timeout, Duration};
use serial_test::serial;

const EVENT_TIMEOUT: Duration = Duration::from_secs(5);

struct Sse<'c> {
    response: LocalResponse<'c>,
    buffer: String,
}

impl<'c> Sse<'c> {
    async fn open(client: &'c Client) -> Sse<'c> {
        let response = client.get("/api/notifications/").dispatch().await;
        assert_eq!(response.status(), Status::Ok);
        Sse {
            response,
            buffer: String::new(),
        }
    }

    /// Next (event, data) pair. Frames without an event name, such as `retry`, are skipped.
    async fn next_event(&mut self) -> (String, String) {
        loop {
            while let Some(end) = self.buffer.find("\n\n") {
                let frame: String = self.buffer.drain(..end + 2).collect();
                let mut event = None;
                let mut data = String::new();
                for line in frame.lines() {
                    if let Some(v) = line.strip_prefix("event:") {
                        event = Some(v.trim().to_string());
                    } else if let Some(v) = line.strip_prefix("data:") {
                        data = v.trim().to_string();
                    }
                }
                if let Some(event) = event {
                    return (event, data);
                }
            }
            let mut chunk = [0u8; 1024];
            let n = timeout(EVENT_TIMEOUT, self.response.read(&mut chunk))
                .await
                .expect("timed out waiting for SSE data")
                .expect("read SSE stream");
            assert!(n > 0, "SSE stream ended");
            self.buffer.push_str(&String::from_utf8_lossy(&chunk[..n]));
        }
    }

    /// Skips events until one with this name and data is seen
    async fn wait_for(&mut self, event: &str, data: &str) {
        let mut seen = Vec::new();
        let found = timeout(EVENT_TIMEOUT, async {
            loop {
                let (e, d) = self.next_event().await;
                if e == event && d == data {
                    return;
                }
                seen.push(format!("{}: {}", e, d));
            }
        })
        .await;
        assert!(
            found.is_ok(),
            "no '{}' event with data '{}'. Seen: {:?}",
            event,
            data,
            seen
        );
    }
}

async fn make_async_client() -> Client {
    Client::tracked(my_rocket(make_test_conf())).await.unwrap()
}

async fn post_ok(client: &Client, path: &str) {
    let response = client.post(path.to_string()).dispatch().await;
    assert_eq!(response.status(), Status::Ok, "POST {}", path);
}

fn status_data(net: &str, debug: &str, beta: &str) -> String {
    format!("net--{}--debug--{}--beta--{}", net, debug, beta)
}

async fn all_disabled(client: &Client) {
    for name in ["net", "debug", "beta"] {
        post_ok(client, &format!("/api/{}/disable", name)).await;
    }
}

#[rocket::async_test]
#[serial]
async fn initial_events_report_state() {
    let client = make_async_client().await;
    all_disabled(&client).await;
    post_ok(&client, "/api/settings/languages/es/fr").await;
    let mut sse = Sse::open(&client).await;
    sse.wait_for("status", &status_data("disabled", "disabled", "disabled")).await;
    sse.wait_for("languages", "es/fr").await;
}

#[rocket::async_test]
#[serial]
async fn atomics_enable_and_disable_are_notified() {
    let client = make_async_client().await;
    all_disabled(&client).await;
    let mut sse = Sse::open(&client).await;
    sse.wait_for("status", &status_data("disabled", "disabled", "disabled")).await;

    post_ok(&client, "/api/net/enable").await;
    sse.wait_for("misc", "info--5--net--enable").await;
    sse.wait_for("status", &status_data("enabled", "disabled", "disabled")).await;

    post_ok(&client, "/api/debug/enable").await;
    sse.wait_for("misc", "info--5--debug--enable").await;
    sse.wait_for("status", &status_data("enabled", "enabled", "disabled")).await;

    post_ok(&client, "/api/beta/enable").await;
    sse.wait_for("misc", "info--5--beta--enable").await;
    sse.wait_for("status", &status_data("enabled", "enabled", "enabled")).await;

    post_ok(&client, "/api/net/disable").await;
    sse.wait_for("misc", "info--5--net--disable").await;
    sse.wait_for("status", &status_data("disabled", "enabled", "enabled")).await;

    post_ok(&client, "/api/debug/disable").await;
    sse.wait_for("misc", "info--5--debug--disable").await;
    sse.wait_for("status", &status_data("disabled", "disabled", "enabled")).await;

    post_ok(&client, "/api/beta/disable").await;
    sse.wait_for("misc", "info--5--beta--disable").await;
    sse.wait_for("status", &status_data("disabled", "disabled", "disabled")).await;
}

#[rocket::async_test]
#[serial]
async fn language_changes_are_notified() {
    let client = make_async_client().await;
    all_disabled(&client).await;
    let mut sse = Sse::open(&client).await;
    sse.wait_for("languages", "en").await;

    post_ok(&client, "/api/settings/languages/fr/en").await;
    sse.wait_for("languages", "fr/en").await;

    post_ok(&client, "/api/settings/languages/es").await;
    sse.wait_for("languages", "es").await;

    // An invalid POST leaves the languages unchanged, so there is no new event
    let response = client.post("/api/settings/languages/EN").dispatch().await;
    assert_eq!(response.status(), Status::BadRequest);
    post_ok(&client, "/api/settings/languages/en/fr").await;
    sse.wait_for("languages", "en/fr").await;
}

#[rocket::async_test]
#[serial]
async fn typography_changes_are_notified() {
    let client = make_async_client().await;
    all_disabled(&client).await;
    post_ok(&client, "/api/settings/typography/firstFonts/small/ltr").await;
    let mut sse = Sse::open(&client).await;
    sse.wait_for("typography", "firstFonts--small--ltr").await;

    post_ok(&client, "/api/settings/typography/secondFonts/x-large/rtl").await;
    sse.wait_for("misc", "info--3--typography--change").await;
    sse.wait_for("typography", "secondFonts--x-large--rtl").await;

    let response = client
        .post("/api/settings/typography/thirdFonts/huge/ltr")
        .dispatch()
        .await;
    assert_eq!(response.status(), Status::BadRequest);
    post_ok(&client, "/api/settings/typography/fourthFonts/medium/ltr").await;
    sse.wait_for("typography", "fourthFonts--medium--ltr").await;
}
