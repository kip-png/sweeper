mod common;
use common::{page, product, variant};
use std::{
    path::Path,
    process::{Command, Output},
};
use wiremock::{
    Mock, MockServer, ResponseTemplate,
    matchers::{method, path},
};

fn bin(dir: &Path, args: &[&str], webhook: Option<&str>) -> Output {
    let mut c = Command::new(env!("CARGO_BIN_EXE_sweeper"));
    c.current_dir(dir)
        .args(args)
        .env_remove("SWEEP_DISCORD_WEBHOOK");
    if let Some(w) = webhook {
        c.env("SWEEP_DISCORD_WEBHOOK", w);
    }
    c.output().unwrap()
}

fn stdout(o: &Output) -> String {
    String::from_utf8_lossy(&o.stdout).into_owned()
}

async fn setup() -> (MockServer, tempfile::TempDir) {
    let s = MockServer::start().await;
    Mock::given(path("/products.json"))
        .respond_with(
            ResponseTemplate::new(200).set_body_string(page(vec![product(
                1,
                "Widget",
                vec![variant(7, "10.00", true)],
            )])),
        )
        .mount(&s)
        .await;
    let d = tempfile::tempdir().unwrap();
    std::fs::write(d.path().join("sweep.toml"), format!(
        "[[stores]]\nname=\"shop\"\nbase_url=\"{}\"\n[[watches]]\nstore=\"shop\"\ntitle_regex=\"Widget\"\n", s.uri()
    )).unwrap();
    (s, d)
}

#[test]
fn help_and_bad_args() {
    let d = tempfile::tempdir().unwrap();
    let h = bin(d.path(), &["--help"], None);
    assert!(h.status.success() && stdout(&h).contains("run") && stdout(&h).contains("probe"));
    assert_eq!(
        bin(d.path(), &["run", "--dry-run", "--seed"], None)
            .status
            .code(),
        Some(2)
    );
    let o = bin(d.path(), &["--config", "nope.toml", "run"], None);
    assert_eq!(o.status.code(), Some(2));
    assert!(String::from_utf8_lossy(&o.stderr).contains("cannot read config"));
}

#[tokio::test(flavor = "multi_thread")]
async fn seed_then_dry_run_is_quiet_and_never_posts() {
    let (s, d) = setup().await;
    let hook = MockServer::start().await;
    Mock::given(method("POST"))
        .respond_with(ResponseTemplate::new(204))
        .expect(0)
        .mount(&hook)
        .await;
    let url = format!("{}/hook", hook.uri());

    let o = bin(d.path(), &["run", "--seed"], Some(&url));
    assert!(o.status.success(), "{o:?}");
    assert_eq!(stdout(&o), "");
    assert!(d.path().join("sweep-state.json").exists());

    // make state stale so dry-run would alert, then confirm it neither sends nor saves
    std::fs::write(
        d.path().join("sweep-state.json"),
        r#"{"version":1,"variants":{}}"#,
    )
    .unwrap();
    let before = std::fs::read(d.path().join("sweep-state.json")).unwrap();
    let o = bin(d.path(), &["run", "--dry-run"], Some(&url));
    assert!(o.status.success());
    assert!(stdout(&o).contains("[shop] NEW Widget"));
    assert_eq!(
        std::fs::read(d.path().join("sweep-state.json")).unwrap(),
        before,
        "dry-run must not write state"
    );
    drop(s);
}

#[tokio::test(flavor = "multi_thread")]
async fn failed_webhook_is_retried_next_run() {
    let (_s, d) = setup().await;
    let hook = MockServer::start().await;
    Mock::given(method("POST"))
        .respond_with(ResponseTemplate::new(500))
        .up_to_n_times(1)
        .with_priority(1)
        .mount(&hook)
        .await;
    Mock::given(method("POST"))
        .respond_with(ResponseTemplate::new(204))
        .with_priority(2)
        .mount(&hook)
        .await;
    let url = format!("{}/hook/SECRET", hook.uri());

    let o1 = bin(d.path(), &["run"], Some(&url));
    assert_eq!(o1.status.code(), Some(1), "delivery failure => exit 1");
    assert!(!String::from_utf8_lossy(&o1.stderr).contains("SECRET"));
    let o2 = bin(d.path(), &["run"], Some(&url));
    assert!(o2.status.success());
    assert!(
        stdout(&o2).contains("NEW Widget"),
        "alert retried: {}",
        stdout(&o2)
    );
    let o3 = bin(d.path(), &["run"], Some(&url));
    assert!(o3.status.success() && stdout(&o3).is_empty());
    assert_eq!(hook.received_requests().await.unwrap().len(), 2);
}
