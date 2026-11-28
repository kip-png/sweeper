use crate::shopify::{Product, ProductsResponse};
use anyhow::{Context, Result, bail};
use std::time::Duration;

pub const PAGE_LIMIT: usize = 250;

/// Takes a base URL (not a bare domain) so tests can point at a mock server.
/// Any failure fails the whole store: a partial catalog is never trusted.
pub async fn fetch_all_products(
    client: &reqwest::Client,
    base_url: &str,
    page_delay: Duration,
    max_pages: u32,
) -> Result<Vec<Product>> {
    let base = base_url.trim_end_matches('/');
    let mut all = Vec::new();
    for page in 1..=max_pages {
        if page > 1 && !page_delay.is_zero() {
            tokio::time::sleep(page_delay).await;
        }
        let url = format!("{base}/products.json?limit={PAGE_LIMIT}&page={page}");
        let body = client
            .get(&url)
            .send()
            .await
            .with_context(|| format!("request failed: {url}"))?
            .error_for_status()
            .with_context(|| format!("bad status: {url}"))?
            .text()
            .await
            .with_context(|| format!("body read failed: {url}"))?;
        let parsed: ProductsResponse = serde_json::from_str(&body)
            .with_context(|| format!("non-JSON or unexpected shape from {url}"))?;
        let n = parsed.products.len();
        all.extend(parsed.products);
        if n < PAGE_LIMIT {
            return Ok(all);
        }
    }
    bail!("hit max_pages={max_pages} at {base}; catalog scan incomplete")
}
