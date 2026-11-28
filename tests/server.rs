mod common;
use common::*;
use serde_json::{Value, json};
use std::{path::PathBuf, sync::Arc, time::Duration};
use sweeper::{
    server::{App, Paths, router},
    state::State,
};
use wiremock::{
    Mock, MockServer, ResponseTemplate,
    matchers::{method, path},
};

struct Rig {
    base: String,
    dir: tempfile::TempDir,
    http: reqwest::Client,
    _app: Arc<App>,
}

impl Rig {
    fn file(&self, name: &str) -> PathBuf {
        self.dir.path().join(name)
    }
    async fn get(&self, p: &str) -> reqwest::Response {
        self.http
            .get(format!("{}{p}", self.base))
            .send()
            .await
            .unwrap()
    }
    async fn post(&self, p: &str, body: Option<Value>) -> reqwest::Response {
        let mut r = self
            .http
            .post(format!("{}{p}", self.base))
            .header("x-sweeper", "1");
        if let Some(b) = body {
            r = r.json(&b);
        }
        r.send().await.unwrap()
    }
    async fn delete(&self, p: &str) -> reqwest::Response {
        self.http
            .delete(format!("{}{p}", self.base))
            .header("x-sweeper", "1")
            .send()
            .await
            .unwrap()
    }
    async fn snapshot(&self) -> Value {
        self.get("/api/snapshot").await.json().await.unwrap()
    }
}

async fn rig(config: String, webhook: Option<String>) -> Rig {
    let dir = tempfile::tempdir().unwrap();
    std::fs::write(dir.path().join("sweep.toml"), config).unwrap();
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let port = listener.local_addr().unwrap().port();
    let paths = Paths {
        config: dir.path().join("sweep.toml"),
        state: dir.path().join("sweep-state.json"),
        alerts: dir.path().join("sweep-alerts.jsonl"),
    };
    let app = App::new(
        paths,
        reqwest::Client::new(),
        Duration::ZERO,
        None,
        port,
        webhook,
    );
    let r = router(app.clone());
    tokio::spawn(async move { axum::serve(listener, r).await.unwrap() });
    Rig {
        base: format!("http://127.0.0.1:{port}"),
        dir,
        http: reqwest::Client::new(),
        _app: app,
    }
}

async fn store_with(body: String) -> MockServer {
    let s = MockServer::start().await;
    Mock::given(path("/products.json"))
        .respond_with(ResponseTemplate::new(200).set_body_string(body))
        .mount(&s)
        .await;
    s
}

fn widget_page(price: &str) -> String {
    page(vec![
        product(1, "Widget", vec![variant(7, price, true)]),
        product(2, "Gizmo", vec![variant(8, "5.00", true)]),
    ])
}

#[tokio::test(flavor = "multi_thread")]
async fn serves_the_app_with_tight_headers() {
    let s = store_with(widget_page("10.00")).await;
    let r = rig(cfg_text(&s.uri(), "Widget", None), None).await;
    let index = r.get("/").await;
    assert_eq!(index.status(), 200);
    assert!(
        index.headers()["content-type"]
            .to_str()
            .unwrap()
            .starts_with("text/html")
    );
    assert!(
        index.headers()["content-security-policy"]
            .to_str()
            .unwrap()
            .contains("script-src 'self'")
    );
    for (p, ty) in [
        ("/app.js", "text/javascript"),
        ("/app.css", "text/css"),
        ("/fonts/saira.woff2", "font/woff2"),
        ("/fonts/martian-mono.woff2", "font/woff2"),
    ] {
        let res = r.get(p).await;
        assert_eq!(res.status(), 200, "{p}");
        assert!(
            res.headers()["content-type"]
                .to_str()
                .unwrap()
                .starts_with(ty),
            "{p}"
        );
    }
    let snap = r.snapshot().await;
    assert_eq!(snap["seeded"], false);
    assert_eq!(snap["watches"][0]["label"], "Widget");
    assert_eq!(snap["watches"][0]["is_regex"], true);
    assert_eq!(snap["stores"][0]["name"], "shop");
}

#[tokio::test(flavor = "multi_thread")]
async fn blocks_foreign_hosts_and_headerless_writes() {
    let s = store_with(widget_page("10.00")).await;
    let r = rig(cfg_text(&s.uri(), "Widget", None), None).await;
    let evil = r
        .http
        .get(format!("{}/api/snapshot", r.base))
        .header("host", "evil.test")
        .send()
        .await
        .unwrap();
    assert_eq!(evil.status(), 403);
    let no_header = r
        .http
        .post(format!("{}/api/sweep", r.base))
        .send()
        .await
        .unwrap();
    assert_eq!(no_header.status(), 403);
    assert!(
        s.received_requests().await.unwrap().is_empty(),
        "nothing swept"
    );
}

#[tokio::test(flavor = "multi_thread")]
async fn snapshot_never_leaks_the_webhook() {
    let s = store_with(widget_page("10.00")).await;
    let cfg = format!(
        "[alerts]\ndiscord_webhook = \"https://discord.test/hook/SECRET\"\n{}",
        cfg_text(&s.uri(), "Widget", None)
    );
    let r = rig(cfg, None).await;
    let text = r.get("/api/snapshot").await.text().await.unwrap();
    assert!(!text.contains("SECRET"), "{text}");
    assert!(text.contains(r#""discord":true"#));
}

#[tokio::test(flavor = "multi_thread")]
async fn first_sweep_is_quiet_then_changes_alert_and_log() {
    let s = store_with(widget_page("10.00")).await;
    let hook = MockServer::start().await;
    Mock::given(method("POST"))
        .respond_with(ResponseTemplate::new(204))
        .expect(1)
        .mount(&hook)
        .await;
    let r = rig(
        cfg_text(&s.uri(), "Widget", None),
        Some(format!("{}/hook", hook.uri())),
    )
    .await;

    let first: Value = r.post("/api/sweep", None).await.json().await.unwrap();
    assert!(
        first["notice"]
            .as_str()
            .unwrap()
            .starts_with("First reading saved quietly"),
        "{first}"
    );
    assert_eq!(first["snapshot"]["seeded"], true);
    assert_eq!(first["snapshot"]["last_sweep"]["mode"], "seed");
    assert_eq!(first["snapshot"]["products"][0]["title"], "Widget");
    assert_eq!(
        first["snapshot"]["products"][0]["image"],
        "https://cdn.test/p1.jpg"
    );

    s.reset().await;
    Mock::given(path("/products.json"))
        .respond_with(ResponseTemplate::new(200).set_body_string(widget_page("8.00")))
        .mount(&s)
        .await;
    let second: Value = r.post("/api/sweep", None).await.json().await.unwrap();
    assert_eq!(second["notice"], "Sweep done. 1 alert.");
    let alerts = &second["snapshot"]["alerts"];
    assert_eq!(alerts.as_array().unwrap().len(), 1);
    assert_eq!(
        alerts[0]["event"],
        json!({"kind": "price_drop", "from": 1000, "to": 800})
    );
    assert_eq!(second["snapshot"]["totals"]["drops_7d"], 1);
    assert_eq!(
        second["snapshot"]["products"][0]["variants"][0]["prev_price_cents"],
        1000
    );
    assert!(r.file("sweep-alerts.jsonl").exists());
}

#[tokio::test(flavor = "multi_thread")]
async fn add_and_remove_a_watch_round_trip() {
    let s = store_with(widget_page("10.00")).await;
    let hook = MockServer::start().await;
    Mock::given(method("POST"))
        .respond_with(ResponseTemplate::new(204))
        .expect(0)
        .mount(&hook)
        .await;
    let r = rig(
        cfg_text(&s.uri(), "Widget", None),
        Some(format!("{}/hook", hook.uri())),
    )
    .await;
    r.post("/api/sweep", None).await; // seed

    let added = r
        .post(
            "/api/watches",
            Some(json!({"store": "shop", "query": "gizmo", "max_price": "$6"})),
        )
        .await;
    assert_eq!(added.status(), 200);
    let added: Value = added.json().await.unwrap();
    assert!(
        added["notice"]
            .as_str()
            .unwrap()
            .contains("1 matching variants saved quietly"),
        "{added}"
    );
    let gizmo = added["snapshot"]["watches"]
        .as_array()
        .unwrap()
        .iter()
        .find(|w| w["label"] == "gizmo")
        .unwrap()
        .clone();
    assert_eq!(
        (gizmo["max_price_cents"].as_i64(), gizmo["deals"].as_i64()),
        (Some(600), Some(1))
    );
    let text = std::fs::read_to_string(r.file("sweep.toml")).unwrap();
    assert!(
        text.contains("# my notes stay put") && text.contains(r#"title_regex = "(?i)gizmo""#),
        "{text}"
    );

    let quiet: Value = r.post("/api/sweep", None).await.json().await.unwrap();
    assert_eq!(
        quiet["notice"], "Sweep done. Nothing new.",
        "seeded watch stays quiet"
    );

    let id = gizmo["id"].as_str().unwrap();
    let removed = r.delete(&format!("/api/watches/{id}")).await;
    assert_eq!(removed.status(), 200);
    let st = State::load(&r.file("sweep-state.json")).unwrap();
    assert!(st.get("shop", 8).is_none(), "pruned with its watch");
    assert_eq!(r.delete(&format!("/api/watches/{id}")).await.status(), 404);
}

#[tokio::test(flavor = "multi_thread")]
async fn bad_watch_requests_explain_themselves() {
    let s = store_with(widget_page("10.00")).await;
    let r = rig(cfg_text(&s.uri(), "Widget", None), None).await;
    for (body, needle) in [
        (json!({"store": "shop", "query": "  "}), "keyword"),
        (json!({"store": "nope", "query": "x"}), "unknown store"),
        (
            json!({"store": "shop", "query": "(oops", "regex": true}),
            "title_regex",
        ),
        (
            json!({"store": "shop", "query": "x", "max_price": "cheap"}),
            "Max price",
        ),
        (
            json!({"store": "shop", "query": "Widget", "regex": true}),
            "already exists",
        ),
    ] {
        let res = r.post("/api/watches", Some(body.clone())).await;
        assert_eq!(res.status(), 400, "{body}");
        let err: Value = res.json().await.unwrap();
        assert!(
            err["error"].as_str().unwrap().contains(needle),
            "{body} -> {err}"
        );
    }
}

#[tokio::test(flavor = "multi_thread")]
async fn overlapping_sweeps_get_409() {
    let s = MockServer::start().await;
    Mock::given(path("/products.json"))
        .respond_with(
            ResponseTemplate::new(200)
                .set_body_string(widget_page("10.00"))
                .set_delay(Duration::from_millis(700)),
        )
        .mount(&s)
        .await;
    let r = rig(cfg_text(&s.uri(), "Widget", None), None).await;
    let (a, b) = tokio::join!(r.post("/api/sweep", None), async {
        tokio::time::sleep(Duration::from_millis(150)).await;
        let busy: Value = r.snapshot().await;
        assert_eq!(busy["sweeping"], true);
        r.post("/api/sweep", None).await
    });
    assert_eq!(a.status(), 200);
    assert_eq!(b.status(), 409);
}
