mod common;
use common::*;
use std::time::Duration;
use sweeper::{
    alertlog,
    config::Watch,
    diff::Event,
    engine::{Ctx, Mode, execute, prune_unwatched, seed_new_only},
    state::{State, VariantState},
};
use wiremock::{Mock, MockServer, ResponseTemplate, matchers::path};

async fn serve(s: &MockServer, body: String) {
    s.reset().await;
    Mock::given(path("/products.json"))
        .respond_with(ResponseTemplate::new(200).set_body_string(body))
        .mount(s)
        .await;
}

fn ctx<'a>(client: &'a reqwest::Client, log: Option<&'a std::path::Path>) -> Ctx<'a> {
    Ctx {
        client,
        page_delay: Duration::ZERO,
        webhook: None,
        alert_log: log,
    }
}

fn widget(available: bool, price: &str) -> String {
    page(vec![
        product(1, "Widget", vec![variant(7, price, available)]),
        product(2, "Filler", vec![variant(99, "1.00", true)]),
    ])
}

#[tokio::test]
async fn vanished_variant_alerts_restock_when_it_returns() {
    let s = MockServer::start().await;
    let cfg = cfg_one(&s.uri(), "Widget", None);
    let client = reqwest::Client::new();
    let mut st = State::default();

    serve(&s, widget(true, "10.00")).await;
    execute(&ctx(&client, None), &cfg, &mut st, Mode::Seed).await;
    // sold out and hidden from products.json entirely (common on Shopify)
    serve(
        &s,
        page(vec![product(2, "Filler", vec![variant(99, "1.00", true)])]),
    )
    .await;
    let r = execute(&ctx(&client, None), &cfg, &mut st, Mode::Run).await;
    assert!(r.outcome.alerts.is_empty(), "disappearing never alerts");
    assert_eq!(
        st.get("shop", 7),
        Some(&VariantState {
            price_cents: 1000,
            available: false
        })
    );
    assert!(!st.items["shop:7"].listed);

    serve(&s, widget(true, "10.00")).await;
    let r = execute(&ctx(&client, None), &cfg, &mut st, Mode::Run).await;
    assert_eq!(r.outcome.alerts.len(), 1);
    assert_eq!(r.outcome.alerts[0].event, Event::Restock);
    assert!(st.items["shop:7"].listed);
}

#[tokio::test]
async fn empty_catalog_and_unknown_stock_do_not_unlist() {
    let s = MockServer::start().await;
    let cfg = cfg_one(&s.uri(), "Widget", None);
    let client = reqwest::Client::new();
    let mut st = State::default();
    serve(&s, widget(true, "10.00")).await;
    execute(&ctx(&client, None), &cfg, &mut st, Mode::Seed).await;

    serve(&s, page(vec![])).await;
    execute(&ctx(&client, None), &cfg, &mut st, Mode::Run).await;
    assert!(
        st.get("shop", 7).unwrap().available,
        "empty catalog looks like a block, not a sellout"
    );

    serve(
        &s,
        page(vec![
            serde_json::json!({"id": 1, "title": "Widget", "handle": "p1",
        "variants": [{"id": 7, "title": "v7", "price": "10.00"}]}),
        ]),
    )
    .await;
    execute(&ctx(&client, None), &cfg, &mut st, Mode::Run).await;
    assert!(
        st.get("shop", 7).unwrap().available,
        "listed but unknown stock stays as it was"
    );
}

#[tokio::test]
async fn records_item_metadata_price_moves_and_summary() {
    let s = MockServer::start().await;
    let cfg = cfg_one(&s.uri(), "Widget", None);
    let client = reqwest::Client::new();
    let dir = tempfile::tempdir().unwrap();
    let log = dir.path().join("alerts.jsonl");
    let mut st = State::default();

    serve(&s, widget(true, "20.00")).await;
    execute(&ctx(&client, Some(&log)), &cfg, &mut st, Mode::Seed).await;
    let item = &st.items["shop:7"];
    assert_eq!(item.product_title, "Widget");
    assert_eq!(item.url, format!("{}/products/p1", s.uri()));
    assert_eq!(item.image.as_deref(), Some("https://cdn.test/p1.jpg"));
    assert!(item.first_seen > 0 && item.prev_price_cents.is_none());
    assert_eq!(st.last_sweep.as_ref().unwrap().mode, "seed");
    assert!(
        alertlog::read_all(&log).unwrap().is_empty(),
        "seed logs nothing"
    );

    serve(&s, widget(true, "15.00")).await;
    let r = execute(&ctx(&client, Some(&log)), &cfg, &mut st, Mode::Run).await;
    assert_eq!(r.delivered, 1);
    let item = &st.items["shop:7"];
    assert_eq!(item.prev_price_cents, Some(2000));
    assert!(item.price_changed_at.is_some());
    let sum = st.last_sweep.as_ref().unwrap();
    assert_eq!(
        (
            sum.mode.as_str(),
            sum.alerts,
            sum.stores.len(),
            sum.stores[0].ok
        ),
        ("run", 1, 1, true)
    );
    let logged = alertlog::read_all(&log).unwrap();
    assert_eq!(logged.len(), 1);
    assert_eq!(
        logged[0].event,
        Event::PriceDrop {
            from: 2000,
            to: 1500
        }
    );
    assert_eq!(logged[0].product_title, "Widget");
}

#[tokio::test]
async fn dry_run_leaves_summary_and_log_alone() {
    let s = MockServer::start().await;
    let cfg = cfg_one(&s.uri(), "Widget", None);
    let client = reqwest::Client::new();
    let dir = tempfile::tempdir().unwrap();
    let log = dir.path().join("alerts.jsonl");
    let mut st = State::default();
    serve(&s, widget(true, "20.00")).await;
    let r = execute(&ctx(&client, Some(&log)), &cfg, &mut st, Mode::DryRun).await;
    assert_eq!(r.outcome.alerts.len(), 1);
    assert!(st.last_sweep.is_none());
    assert!(!log.exists());
}

#[tokio::test]
async fn seeding_a_new_watch_only_adds_unseen_variants() {
    let s = MockServer::start().await;
    serve(
        &s,
        page(vec![product(
            1,
            "Widget",
            vec![variant(7, "10.00", true), variant(8, "12.00", true)],
        )]),
    )
    .await;
    let cfg = cfg_one(&s.uri(), "Widget", None);
    let client = reqwest::Client::new();
    let mut st = State::default();
    // v7 is already tracked by another watch, and its price has since dropped (pending alert)
    st.set(
        "shop",
        7,
        VariantState {
            price_cents: 1500,
            available: true,
        },
    );

    let w = Watch {
        store: "shop".into(),
        title_regex: "Widget".into(),
        max_price_cents: None,
    };
    let added = seed_new_only(&ctx(&client, None), &cfg, &w, &mut st)
        .await
        .unwrap();
    assert_eq!(added, 1);
    assert_eq!(
        st.get("shop", 7).unwrap().price_cents,
        1500,
        "existing variant untouched"
    );
    assert!(st.get("shop", 8).is_some() && st.items.contains_key("shop:8"));

    let r = execute(&ctx(&client, None), &cfg, &mut st, Mode::Run).await;
    assert_eq!(r.outcome.alerts.len(), 1, "only the pending drop alerts");
    assert_eq!(r.outcome.alerts[0].variant_id, 7);
}

#[tokio::test]
async fn seeding_reports_an_unreachable_store() {
    let s = MockServer::start().await;
    Mock::given(path("/products.json"))
        .respond_with(ResponseTemplate::new(503))
        .mount(&s)
        .await;
    let cfg = cfg_one(&s.uri(), "Widget", None);
    let w = cfg.watches[0].clone();
    let mut st = State::default();
    let e = seed_new_only(&ctx(&reqwest::Client::new(), None), &cfg, &w, &mut st)
        .await
        .unwrap_err();
    assert!(e.to_string().contains("503"), "{e}");
    assert!(st.variants.is_empty());
}

#[tokio::test]
async fn prune_drops_only_unwatched_items() {
    let s = MockServer::start().await;
    serve(
        &s,
        page(vec![
            product(1, "Widget", vec![variant(7, "10.00", true)]),
            product(2, "Gizmo", vec![variant(8, "5.00", true)]),
        ]),
    )
    .await;
    let both = sweeper::config::parse_toml(&format!(
        "[[stores]]\nname=\"shop\"\nbase_url=\"{}\"\n[[watches]]\nstore=\"shop\"\ntitle_regex=\"Widget\"\n[[watches]]\nstore=\"shop\"\ntitle_regex=\"Gizmo\"\n",
        s.uri()
    )).unwrap();
    let mut st = State::default();
    execute(
        &ctx(&reqwest::Client::new(), None),
        &both,
        &mut st,
        Mode::Seed,
    )
    .await;
    st.set(
        "shop",
        555,
        VariantState {
            price_cents: 1,
            available: true,
        },
    ); // no metadata: kept

    let widget_only = cfg_one(&s.uri(), "Widget", None);
    assert_eq!(prune_unwatched(&widget_only, &mut st), 1);
    assert!(
        st.get("shop", 7).is_some() && st.get("shop", 8).is_none() && st.get("shop", 555).is_some()
    );
}
