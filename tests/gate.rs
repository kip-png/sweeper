use regex::Regex;
use sweeper::{
    gate::{observe, within_cap},
    shopify::{Product, ProductsResponse},
};

fn products() -> Vec<Product> {
    let r: ProductsResponse = serde_json::from_str(include_str!("fixtures/products.json")).unwrap();
    r.products
}

#[test]
fn observes_all_title_matched_variants_including_sold_out_and_over_cap() {
    let re = Regex::new("(?i)FLIPPER ZERO").unwrap();
    let obs = observe("shop", &re, &products()[0]);
    assert_eq!(obs.len(), 2);
    assert_eq!(obs[0].price_cents, 16900);
    assert!(!obs[1].available);
    assert!(within_cap(&obs[0], Some(20000)));
    assert!(!within_cap(&obs[1], Some(20000)));
    assert!(within_cap(&obs[1], None));
}

#[test]
fn unknown_availability_is_skipped() {
    let re = Regex::new("(?i)mystery").unwrap();
    let obs = observe("shop", &re, &products()[2]);
    assert_eq!(
        obs.iter().map(|o| o.variant_id).collect::<Vec<_>>(),
        vec![33]
    );
}

#[test]
fn title_mismatch_is_empty() {
    let re = Regex::new("(?i)jacket").unwrap();
    assert!(observe("shop", &re, &products()[0]).is_empty());
}
