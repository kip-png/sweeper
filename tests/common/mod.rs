#![allow(dead_code)]
use serde_json::{Value, json};

pub fn variant(id: u64, price: &str, available: bool) -> Value {
    json!({ "id": id, "title": format!("v{id}"), "price": price, "available": available })
}

pub fn product(id: u64, title: &str, variants: Vec<Value>) -> Value {
    json!({ "id": id, "title": title, "handle": format!("p{id}"),
            "images": [{ "src": format!("https://cdn.test/p{id}.jpg") }], "variants": variants })
}

pub fn page(products: Vec<Value>) -> String {
    json!({ "products": products }).to_string()
}

/// n filler products that no watch matches.
pub fn filler(n: u64, start: u64) -> Vec<Value> {
    (start..start + n)
        .map(|i| product(i, "Filler", vec![variant(i * 10, "1.00", true)]))
        .collect()
}

pub fn cfg_text(uri: &str, regex: &str, cap: Option<i64>) -> String {
    let cap = cap
        .map(|c| format!("max_price_cents = {c}\n"))
        .unwrap_or_default();
    format!(
        "# my notes stay put\n[[stores]]\nname = \"shop\"\nbase_url = \"{uri}\"\n\n[[watches]]\nstore = \"shop\"\ntitle_regex = \"{regex}\"\n{cap}"
    )
}

pub fn cfg_one(uri: &str, regex: &str, cap: Option<i64>) -> sweeper::config::Config {
    sweeper::config::parse_toml(&cfg_text(uri, regex, cap)).unwrap()
}
