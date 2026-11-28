mod common;
use common::*;
use std::time::Duration;
use sweeper::{
    config::parse_toml,
    run::sweep,
    state::{State, VariantState},
};
use wiremock::{
    Mock, MockServer, ResponseTemplate,
    matchers::{path, query_param},
};

async fn serve(s: &MockServer, body: String) {
    s.reset().await;
    Mock::given(path("/products.json"))
        .respond_with(ResponseTemplate::new(200).set_body_string(body))
        .mount(s)
        .await;
}

async fn run(cfg: &sweeper::config::Config, st: &mut State) -> sweeper::run::Outcome {
    sweep(cfg, st, &reqwest::Client::new(), Duration::ZERO).await
}

#[tokio::test]
async fn first_run_alerts_then_suppresses() {
    let s = MockServer::start().await;
    serve(&s, include_str!("fixtures/products.json").into()).await;
    let cfg = cfg_one(&s.uri(), "(?i)flipper zero", Some(20000));
    let mut st = State::default();
    let first = run(&cfg, &mut st).await;
    assert_eq!(
        first.messages(),
        vec![format!(
            "[shop] NEW Flipper Zero / Default $169.00 {}/products/flipper-zero",
            s.uri()
        )]
    );
    assert!(first.failed_stores.is_empty());
    // the over-cap, sold-out Bundle is still tracked
    assert_eq!(
        st.get("shop", 12),
        Some(&VariantState {
            price_cents: 24950,
            available: false
        })
    );
    assert!(run(&cfg, &mut st).await.alerts.is_empty());
}

#[tokio::test]
async fn crossing_the_price_cap() {
    let s = MockServer::start().await;
    let cfg = cfg_one(&s.uri(), "Widget", Some(20000));
    let mut st = State::default();
    let at = |p: &str| page(vec![product(1, "Widget", vec![variant(7, p, true)])]);

    serve(&s, at("250.00")).await;
    assert!(
        run(&cfg, &mut st).await.alerts.is_empty(),
        "over cap: quiet but recorded"
    );
    assert_eq!(st.get("shop", 7).unwrap().price_cents, 25000);

    serve(&s, at("190.00")).await;
    let o = run(&cfg, &mut st).await;
    assert_eq!(o.alerts.len(), 1);
    assert!(
        o.alerts[0]
            .message
            .contains("PRICE DROP $250.00 -> $190.00"),
        "{}",
        o.alerts[0].message
    );

    serve(&s, at("260.00")).await;
    assert!(run(&cfg, &mut st).await.alerts.is_empty());
    serve(&s, at("180.00")).await;
    assert!(
        run(&cfg, &mut st).await.alerts[0]
            .message
            .contains("PRICE DROP $260.00 -> $180.00")
    );
}

#[tokio::test]
async fn restock_alerts_once() {
    let s = MockServer::start().await;
    let cfg = cfg_one(&s.uri(), "Widget", None);
    let mut st = State::default();
    let at = |a: bool| page(vec![product(1, "Widget", vec![variant(7, "10.00", a)])]);
    serve(&s, at(false)).await;
    assert!(run(&cfg, &mut st).await.alerts.is_empty());
    serve(&s, at(true)).await;
    assert!(
        run(&cfg, &mut st).await.alerts[0]
            .message
            .contains("RESTOCK")
    );
    assert!(run(&cfg, &mut st).await.alerts.is_empty());
}

#[tokio::test]
async fn overlapping_watches_alert_once_any_cap_qualifies() {
    let s = MockServer::start().await;
    serve(
        &s,
        page(vec![product(
            1,
            "Big Widget",
            vec![variant(7, "150.00", true)],
        )]),
    )
    .await;
    let cfg = parse_toml(&format!(
        "[[stores]]\nname=\"shop\"\nbase_url=\"{}\"\n\
         [[watches]]\nstore=\"shop\"\ntitle_regex=\"Widget\"\nmax_price_cents=10000\n\
         [[watches]]\nstore=\"shop\"\ntitle_regex=\"Big\"\nmax_price_cents=20000\n",
        s.uri()
    ))
    .unwrap();
    let mut st = State::default();
    assert_eq!(run(&cfg, &mut st).await.alerts.len(), 1);
}

#[tokio::test]
async fn mixed_success_and_failure_leaves_failed_store_state_untouched() {
    let good = MockServer::start().await;
    let bad = MockServer::start().await;
    serve(
        &good,
        page(vec![product(1, "Widget", vec![variant(7, "10.00", true)])]),
    )
    .await;
    // bad store: page 1 full, page 2 errors => partial catalog must not be trusted
    Mock::given(path("/products.json"))
        .and(query_param("page", "1"))
        .respond_with(
            ResponseTemplate::new(200).set_body_string(page(
                std::iter::once(product(1, "Widget", vec![variant(7, "1.00", false)]))
                    .chain(filler(249, 2))
                    .collect(),
            )),
        )
        .mount(&bad)
        .await;
    Mock::given(path("/products.json"))
        .and(query_param("page", "2"))
        .respond_with(ResponseTemplate::new(500))
        .mount(&bad)
        .await;

    let cfg = parse_toml(&format!(
        "[[stores]]\nname=\"good\"\nbase_url=\"{}\"\n[[stores]]\nname=\"bad\"\nbase_url=\"{}\"\n\
         [[watches]]\nstore=\"good\"\ntitle_regex=\"Widget\"\n[[watches]]\nstore=\"bad\"\ntitle_regex=\"Widget\"\n",
        good.uri(), bad.uri()
    )).unwrap();
    let known = VariantState {
        price_cents: 999,
        available: true,
    };
    let mut st = State::default();
    st.set("bad", 7, known);
    let o = run(&cfg, &mut st).await;
    assert_eq!(o.failed_stores, vec!["bad".to_string()]);
    assert_eq!(o.alerts.len(), 1);
    assert_eq!(o.alerts[0].store, "good");
    assert_eq!(
        st.get("bad", 7),
        Some(&known),
        "failed store state must be untouched"
    );
}
