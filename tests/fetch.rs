mod common;
use common::{filler, page};
use std::time::Duration;
use sweeper::fetch::fetch_all_products;
use wiremock::{
    Mock, MockServer, ResponseTemplate,
    matchers::{method, path, query_param},
};

fn ok(body: String) -> ResponseTemplate {
    ResponseTemplate::new(200).set_body_string(body)
}

async fn fetch(s: &MockServer, max: u32) -> anyhow::Result<Vec<sweeper::shopify::Product>> {
    fetch_all_products(&reqwest::Client::new(), &s.uri(), Duration::ZERO, max).await
}

#[tokio::test]
async fn single_short_page_makes_one_request() {
    let s = MockServer::start().await;
    Mock::given(method("GET"))
        .and(path("/products.json"))
        .and(query_param("page", "1"))
        .respond_with(ok(include_str!("fixtures/products.json").into()))
        .expect(1)
        .mount(&s)
        .await;
    assert_eq!(fetch(&s, 20).await.unwrap().len(), 3);
}

#[tokio::test]
async fn full_page_then_short_page() {
    let s = MockServer::start().await;
    Mock::given(path("/products.json"))
        .and(query_param("page", "1"))
        .and(query_param("limit", "250"))
        .respond_with(ok(page(filler(250, 1))))
        .expect(1)
        .mount(&s)
        .await;
    Mock::given(path("/products.json"))
        .and(query_param("page", "2"))
        .respond_with(ok(page(filler(3, 1000))))
        .expect(1)
        .mount(&s)
        .await;
    assert_eq!(fetch(&s, 20).await.unwrap().len(), 253);
}

#[tokio::test]
async fn max_pages_exhaustion_is_an_error() {
    let s = MockServer::start().await;
    Mock::given(path("/products.json"))
        .respond_with(ok(page(filler(250, 1))))
        .mount(&s)
        .await;
    let e = fetch(&s, 2).await.unwrap_err();
    assert!(format!("{e:#}").contains("incomplete"), "{e:#}");
}

#[tokio::test]
async fn html_password_page_is_an_error() {
    let s = MockServer::start().await;
    Mock::given(path("/products.json"))
        .respond_with(ok("<html>password</html>".into()))
        .mount(&s)
        .await;
    assert!(format!("{:#}", fetch(&s, 20).await.unwrap_err()).contains("non-JSON"));
}

#[tokio::test]
async fn http_429_and_500_are_errors() {
    for code in [429, 500, 404] {
        let s = MockServer::start().await;
        Mock::given(path("/products.json"))
            .respond_with(ResponseTemplate::new(code))
            .mount(&s)
            .await;
        let e = format!("{:#}", fetch(&s, 20).await.unwrap_err());
        assert!(e.contains(&code.to_string()), "{e}");
    }
}
