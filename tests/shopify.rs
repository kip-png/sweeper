use sweeper::shopify::{ProductsResponse, parse_cents};

#[test]
fn parses_fixture() {
    let resp: ProductsResponse =
        serde_json::from_str(include_str!("fixtures/products.json")).unwrap();
    assert_eq!(resp.products.len(), 3);
    let v = &resp.products[0].variants;
    assert_eq!(v[0].price_cents(), Some(16900));
    assert_eq!(v[0].available, Some(true));
    assert_eq!(v[1].available, Some(false));
    assert_eq!(resp.products[1].vendor, "");
}

#[test]
fn unknown_availability_is_none_not_false() {
    let resp: ProductsResponse =
        serde_json::from_str(include_str!("fixtures/products.json")).unwrap();
    let v = &resp.products[2].variants;
    assert_eq!(v[0].available, None);
    assert_eq!(v[1].available, None);
    assert_eq!(v[2].price_cents(), Some(1250));
}

#[test]
fn cents_parsing() {
    assert_eq!(parse_cents("19.99"), Some(1999));
    assert_eq!(parse_cents("20"), Some(2000));
    assert_eq!(parse_cents("20.5"), Some(2050));
    assert_eq!(parse_cents(" 7.05 "), Some(705));
    assert_eq!(parse_cents("-1.00"), None);
    assert_eq!(parse_cents("1.234"), None);
    assert_eq!(parse_cents("$5"), None);
    assert_eq!(parse_cents("abc"), None);
    assert_eq!(parse_cents(""), None);
    assert_eq!(parse_cents("99999999999999999999"), None);
}

#[test]
fn image_urls_are_lenient_and_https_only() {
    let resp: ProductsResponse =
        serde_json::from_str(include_str!("fixtures/products.json")).unwrap();
    let p = &resp.products;
    assert_eq!(
        p[0].image_for(&p[0].variants[0]).as_deref(),
        Some("https://cdn.shopify.com/s/files/flipper.jpg")
    );
    assert_eq!(
        p[0].image_for(&p[0].variants[1]).as_deref(),
        Some("https://cdn.shopify.com/s/files/bundle.jpg")
    );
    assert_eq!(p[1].image_for(&p[1].variants[0]), None, "images: null");
    assert_eq!(p[2].image_for(&p[2].variants[2]), None, "images: garbage");
}
