use crate::{
    alert::{format_message, product_url},
    config::Config,
    diff::{Event, classify},
    fetch::fetch_all_products,
    gate::{Observation, observe, within_cap},
    state::{ItemInfo, State, StoreResult, VariantState, unix_now},
};
use regex::Regex;
use std::{
    collections::{BTreeMap, HashSet},
    sync::Arc,
    time::Duration,
};
use tokio::{sync::Semaphore, task::JoinSet};

pub const MAX_CONCURRENCY: usize = 6;
pub const MAX_PAGES: u32 = 20;
const MAX_ERROR_CHARS: usize = 240;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Alert {
    pub store: String,
    pub variant_id: u64,
    pub event: Event,
    pub obs: Observation,
    pub url: String,
    pub message: String,
    /// State before this run, so an undelivered alert can be rolled back.
    pub prev: Option<VariantState>,
}

#[derive(Debug, Default)]
pub struct Outcome {
    pub alerts: Vec<Alert>,
    pub failed_stores: Vec<String>,
    pub stores: Vec<StoreResult>,
}

impl Outcome {
    pub fn messages(&self) -> Vec<String> {
        self.alerts.iter().map(|a| a.message.clone()).collect()
    }
}

pub async fn sweep(
    cfg: &Config,
    state: &mut State,
    client: &reqwest::Client,
    page_delay: Duration,
) -> Outcome {
    let sem = Arc::new(Semaphore::new(MAX_CONCURRENCY));
    let mut set = JoinSet::new();
    for store in &cfg.stores {
        if !cfg.watches.iter().any(|w| w.store == store.name) {
            continue;
        }
        let (client, sem) = (client.clone(), sem.clone());
        let (name, base) = (store.name.clone(), store.base_url.clone());
        set.spawn(async move {
            let _permit = sem.acquire_owned().await.expect("semaphore never closed");
            let res = fetch_all_products(&client, &base, page_delay, MAX_PAGES).await;
            (name, base, res)
        });
    }

    let mut out = Outcome::default();
    let mut results = Vec::new();
    while let Some(joined) = set.join_next().await {
        match joined {
            Ok(r) => results.push(r),
            Err(e) => {
                eprintln!("store task panicked: {e}");
                out.failed_stores.push("<panicked>".to_string());
            }
        }
    }
    results.sort_by(|a, b| a.0.cmp(&b.0)); // deterministic alert order

    let now = unix_now();
    for (name, base, res) in results {
        let products = match res {
            Ok(p) => p,
            Err(e) => {
                let msg = format!("{e:#}");
                eprintln!("[{name}] fetch failed, state left untouched: {msg}");
                out.stores.push(StoreResult {
                    name: name.clone(),
                    ok: false,
                    products: 0,
                    error: Some(msg.chars().take(MAX_ERROR_CHARS).collect()),
                });
                out.failed_stores.push(name);
                continue;
            }
        };
        out.stores.push(StoreResult {
            name: name.clone(),
            ok: true,
            products: products.len(),
            error: None,
        });

        // Dedupe across watches: a variant is alert-eligible if ANY matching watch's cap allows it.
        let mut seen: BTreeMap<u64, (Observation, bool)> = BTreeMap::new();
        for w in cfg.watches.iter().filter(|w| w.store == name) {
            let re = Regex::new(&w.title_regex).expect("validated by config::parse_toml");
            for p in &products {
                for obs in observe(&name, &re, p) {
                    let ok = within_cap(&obs, w.max_price_cents);
                    seen.entry(obs.variant_id)
                        .and_modify(|e| e.1 |= ok)
                        .or_insert((obs, ok));
                }
            }
        }
        for (vid, (obs, eligible)) in seen {
            let now_state = obs.state();
            let prev = state.get(&name, vid).copied();
            let url = product_url(&base, &obs.handle);
            if eligible && let Some(event) = classify(prev.as_ref(), &now_state) {
                out.alerts.push(Alert {
                    store: name.clone(),
                    variant_id: vid,
                    message: format_message(&obs, &event, &base),
                    event,
                    obs: obs.clone(),
                    url: url.clone(),
                    prev,
                });
            }
            state.set(&name, vid, now_state);
            record_item(state, &obs, url, prev, now);
        }
        // An empty catalog is more likely a block than a store with nothing in it.
        if !products.is_empty() {
            let present: HashSet<u64> = products
                .iter()
                .flat_map(|p| p.variants.iter().map(|v| v.id))
                .collect();
            mark_unlisted(state, &name, &present, now);
        }
    }
    out.failed_stores.sort();
    out.stores.sort_by(|a, b| a.name.cmp(&b.name));
    out
}

fn record_item(
    state: &mut State,
    obs: &Observation,
    url: String,
    prev: Option<VariantState>,
    now: u64,
) {
    let key = State::key(&obs.store, obs.variant_id);
    let item = state.items.entry(key).or_insert_with(|| ItemInfo {
        handle: String::new(),
        product_title: String::new(),
        variant_title: String::new(),
        url: String::new(),
        image: None,
        first_seen: now,
        last_seen: now,
        listed: true,
        prev_price_cents: None,
        price_changed_at: None,
        stock_changed_at: None,
    });
    item.handle.clone_from(&obs.handle);
    item.product_title.clone_from(&obs.product_title);
    item.variant_title.clone_from(&obs.variant_title);
    item.url = url;
    item.image.clone_from(&obs.image);
    item.last_seen = now;
    item.listed = true;
    if let Some(p) = prev {
        if p.price_cents != obs.price_cents {
            item.prev_price_cents = Some(p.price_cents);
            item.price_changed_at = Some(now);
        }
        if p.available != obs.available {
            item.stock_changed_at = Some(now);
        }
    }
}

/// A tracked variant that is gone from the store's catalog entirely counts as
/// unavailable, so its return alerts as a RESTOCK. Variants still listed but
/// unknown or unmatched are left alone.
fn mark_unlisted(state: &mut State, store: &str, present: &HashSet<u64>, now: u64) {
    let prefix = format!("{store}:");
    let State {
        variants, items, ..
    } = state;
    for (key, vs) in variants
        .range_mut(prefix.clone()..)
        .take_while(|(k, _)| k.starts_with(&prefix))
    {
        let Ok(id) = key[prefix.len()..].parse::<u64>() else {
            continue;
        };
        if present.contains(&id) {
            continue;
        }
        let was_available = vs.available;
        vs.available = false;
        if let Some(item) = items.get_mut(key.as_str()) {
            item.listed = false;
            if was_available {
                item.stock_changed_at = Some(now);
            }
        }
    }
}
