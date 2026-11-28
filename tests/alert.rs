use sweeper::{
    alert::{fmt_cents, format_message, send_discord},
    diff::Event,
    gate::Observation,
};
use wiremock::{
    Mock, MockServer, ResponseTemplate,
    matchers::{body_partial_json, method},
};

fn obs() -> Observation {
    Observation {
        store: "ferro".into(),
        product_title: "Flipper Zero".into(),
        variant_title: "Default".into(),
        handle: "flipper-zero".into(),
        variant_id: 11,
        price_cents: 16900,
        available: true,
        image: None,
    }
}

#[test]
fn cents_format() {
    assert_eq!(fmt_cents(1999), "$19.99");
    assert_eq!(fmt_cents(5), "$0.05");
}

#[test]
fn message_format() {
    assert_eq!(
        format_message(&obs(), &Event::New, "https://shop.test/"),
        "[ferro] NEW Flipper Zero / Default $169.00 https://shop.test/products/flipper-zero"
    );
    assert_eq!(
        format_message(
            &obs(),
            &Event::PriceDrop {
                from: 19900,
                to: 16900
            },
            "https://shop.test"
        ),
        "[ferro] PRICE DROP $199.00 -> $169.00 Flipper Zero / Default $169.00 https://shop.test/products/flipper-zero"
    );
}

#[tokio::test]
async fn discord_payload_disables_mentions() {
    let s = MockServer::start().await;
    Mock::given(method("POST"))
        .and(body_partial_json(
            serde_json::json!({"content": "hi", "allowed_mentions": {"parse": []}}),
        ))
        .respond_with(ResponseTemplate::new(204))
        .expect(1)
        .mount(&s)
        .await;
    send_discord(
        &reqwest::Client::new(),
        &format!("{}/hook/SECRET", s.uri()),
        "hi",
    )
    .await
    .unwrap();
}

#[tokio::test]
async fn discord_error_never_leaks_webhook_url() {
    let s = MockServer::start().await;
    Mock::given(method("POST"))
        .respond_with(ResponseTemplate::new(500))
        .mount(&s)
        .await;
    let e = send_discord(
        &reqwest::Client::new(),
        &format!("{}/hook/SECRET", s.uri()),
        "hi",
    )
    .await
    .unwrap_err();
    let msg = format!("{e:#}");
    assert!(msg.contains("500") && !msg.contains("SECRET"), "{msg}");
    // connection error path
    let e = send_discord(
        &reqwest::Client::new(),
        "http://127.0.0.1:1/hook/SECRET",
        "hi",
    )
    .await
    .unwrap_err();
    assert!(!format!("{e:#}").contains("SECRET"), "{e:#}");
}
