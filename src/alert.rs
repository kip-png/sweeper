use crate::{config::Config, diff::Event, gate::Observation};
use anyhow::{Result, anyhow, bail};

const DISCORD_MAX: usize = 1900;

pub fn fmt_cents(c: i64) -> String {
    format!("${}.{:02}", c / 100, c % 100)
}

pub fn product_url(base_url: &str, handle: &str) -> String {
    format!("{}/products/{}", base_url.trim_end_matches('/'), handle)
}

pub fn format_message(obs: &Observation, event: &Event, base_url: &str) -> String {
    let label = match event {
        Event::New => "NEW".to_string(),
        Event::Restock => "RESTOCK".to_string(),
        Event::PriceDrop { from, to } => {
            format!("PRICE DROP {} -> {}", fmt_cents(*from), fmt_cents(*to))
        }
    };
    format!(
        "[{}] {} {} / {} {} {}",
        obs.store,
        label,
        obs.product_title,
        obs.variant_title,
        fmt_cents(obs.price_cents),
        product_url(base_url, &obs.handle)
    )
}

/// The env var wins over the config file; blank values count as unset.
pub fn resolve_webhook(env: Option<String>, cfg: &Config) -> Option<String> {
    let set = |s: &String| !s.trim().is_empty();
    env.filter(set)
        .or_else(|| cfg.alerts.discord_webhook.clone().filter(set))
}

/// Errors never include the webhook URL (it is a credential).
/// Mentions are disabled so retailer text can't ping @everyone.
pub async fn send_discord(client: &reqwest::Client, webhook: &str, content: &str) -> Result<()> {
    let content: String = content.chars().take(DISCORD_MAX).collect();
    let resp = client
        .post(webhook)
        .json(&serde_json::json!({ "content": content, "allowed_mentions": { "parse": [] } }))
        .send()
        .await
        .map_err(|e| anyhow!("discord request failed: {}", e.without_url()))?;
    if !resp.status().is_success() {
        bail!("discord returned {}", resp.status());
    }
    Ok(())
}
