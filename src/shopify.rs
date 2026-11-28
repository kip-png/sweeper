use serde::Deserialize;
use serde_json::Value;

#[derive(Debug, Deserialize)]
pub struct ProductsResponse {
    pub products: Vec<Product>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct Product {
    pub id: u64,
    pub title: String,
    pub handle: String,
    #[serde(default)]
    pub vendor: String,
    #[serde(default)]
    pub variants: Vec<Variant>,
    /// Kept loose on purpose: an odd image payload must never fail a whole store.
    #[serde(default)]
    pub images: Value,
}

#[derive(Debug, Clone, Deserialize)]
pub struct Variant {
    pub id: u64,
    pub title: String,
    /// Most stores send "19.99"; some send a bare number. Kept raw, parsed on demand.
    pub price: Value,
    /// `None` = the store did not say. Unknown stock is never treated as sold out.
    #[serde(default)]
    pub available: Option<bool>,
    #[serde(default)]
    pub sku: Option<String>,
    #[serde(default)]
    pub featured_image: Value,
}

impl Variant {
    pub fn price_cents(&self) -> Option<i64> {
        match &self.price {
            Value::String(s) => parse_cents(s),
            Value::Number(n) => parse_cents(&n.to_string()),
            _ => None,
        }
    }
}

impl Product {
    /// The variant's own photo if it has one, else the product's first photo. HTTPS only.
    pub fn image_for(&self, v: &Variant) -> Option<String> {
        image_src(&v.featured_image).or_else(|| {
            self.images
                .as_array()
                .and_then(|a| a.first())
                .and_then(image_src)
        })
    }
}

fn image_src(v: &Value) -> Option<String> {
    let src = v.get("src")?.as_str()?;
    if let Some(rest) = src.strip_prefix("//") {
        return Some(format!("https://{rest}"));
    }
    src.starts_with("https://").then(|| src.to_string())
}

/// "19.99" -> 1999. Integer math only; rejects negatives, >2 decimals, junk, overflow.
pub fn parse_cents(s: &str) -> Option<i64> {
    let s = s.trim();
    let (whole, frac) = s.split_once('.').unwrap_or((s, ""));
    if whole.is_empty() || !whole.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    if frac.len() > 2 || !frac.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    let whole: i64 = whole.parse().ok()?;
    let frac_cents: i64 = match frac.len() {
        0 => 0,
        1 => frac.parse::<i64>().ok()? * 10,
        _ => frac.parse().ok()?,
    };
    whole.checked_mul(100)?.checked_add(frac_cents)
}
