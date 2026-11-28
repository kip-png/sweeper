use crate::{shopify::Product, state::VariantState};
use regex::Regex;

/// One title-matched variant with known price AND known availability.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Observation {
    pub store: String,
    pub product_title: String,
    pub variant_title: String,
    pub handle: String,
    pub variant_id: u64,
    pub price_cents: i64,
    pub available: bool,
    pub image: Option<String>,
}

impl Observation {
    pub fn state(&self) -> VariantState {
        VariantState {
            price_cents: self.price_cents,
            available: self.available,
        }
    }
}

/// Record EVERY title-matched variant (over budget and sold out included), so
/// restocks and price moves across the cap are tracked. Variants with unknown
/// price or unknown availability are skipped, never guessed.
pub fn observe(store: &str, re: &Regex, product: &Product) -> Vec<Observation> {
    if !re.is_match(&product.title) {
        return Vec::new();
    }
    product
        .variants
        .iter()
        .filter_map(|v| {
            Some(Observation {
                store: store.to_string(),
                product_title: product.title.clone(),
                variant_title: v.title.clone(),
                handle: product.handle.clone(),
                variant_id: v.id,
                price_cents: v.price_cents()?,
                available: v.available?,
                image: product.image_for(v),
            })
        })
        .collect()
}

/// The price cap only gates alerts, never recording.
pub fn within_cap(obs: &Observation, max_price_cents: Option<i64>) -> bool {
    max_price_cents.is_none_or(|max| obs.price_cents <= max)
}
