//! The dashboard's read model, computed fresh from config + state + alert log.
use crate::{
    alertlog::AlertRecord,
    config::{Config, Watch},
    diff::Event,
    state::{State, StoreResult, SweepSummary},
};
use regex::Regex;
use serde::Serialize;
use std::collections::{BTreeMap, BTreeSet};

pub const RECENT_ALERTS: usize = 60;
const WEEK: u64 = 7 * 24 * 3600;

#[derive(Debug, Serialize)]
pub struct Snapshot {
    pub now: u64,
    pub sweeping: bool,
    pub every_minutes: Option<u64>,
    pub next_sweep_at: Option<u64>,
    pub discord: bool,
    pub seeded: bool,
    pub last_sweep: Option<SweepSummary>,
    pub totals: Totals,
    pub stores: Vec<StoreView>,
    pub watches: Vec<WatchView>,
    pub products: Vec<ProductView>,
    pub alerts: Vec<AlertRecord>,
}

#[derive(Debug, Default, Serialize)]
pub struct Totals {
    /// Variant-level counts (sizes, colors).
    pub tracked: usize,
    pub in_stock: usize,
    pub deals: usize,
    /// Product-level counts.
    pub products: usize,
    pub stock_products: usize,
    pub deal_products: usize,
    pub drops_7d: usize,
}

#[derive(Debug, Serialize)]
pub struct StoreView {
    pub name: String,
    pub base_url: String,
    pub watches: usize,
    pub last: Option<StoreResult>,
}

#[derive(Debug, Serialize)]
pub struct WatchView {
    pub id: String,
    pub store: String,
    pub title_regex: String,
    pub label: String,
    pub is_regex: bool,
    pub max_price_cents: Option<i64>,
    pub matched: usize,
    pub in_stock: usize,
    pub deals: usize,
    pub products: usize,
    pub stock_products: usize,
    pub deal_products: usize,
}

#[derive(Debug, Serialize)]
pub struct ProductView {
    pub id: String,
    pub store: String,
    pub handle: String,
    pub title: String,
    pub url: String,
    pub image: Option<String>,
    pub watch_ids: Vec<String>,
    /// Loosest cap among the watches that match; None if any of them has no cap.
    pub cap_cents: Option<i64>,
    pub min_price_cents: i64,
    pub in_stock: usize,
    pub deals: usize,
    pub last_change_at: Option<u64>,
    pub variants: Vec<VariantView>,
}

#[derive(Debug, Serialize)]
pub struct VariantView {
    pub id: u64,
    pub title: String,
    pub price_cents: i64,
    pub available: bool,
    pub listed: bool,
    pub under_cap: bool,
    pub prev_price_cents: Option<i64>,
    pub price_changed_at: Option<u64>,
    pub stock_changed_at: Option<u64>,
}

pub struct Runtime {
    pub now: u64,
    pub sweeping: bool,
    pub every_minutes: Option<u64>,
    pub next_sweep_at: Option<u64>,
    pub discord: bool,
}

/// Stable id for a watch: FNV-1a over its fields.
pub fn watch_id(w: &Watch) -> String {
    let cap = w.max_price_cents.map(|c| c.to_string()).unwrap_or_default();
    let mut h: u64 = 0xcbf2_9ce4_8422_2325;
    for b in w
        .store
        .bytes()
        .chain([0])
        .chain(w.title_regex.bytes())
        .chain([0])
        .chain(cap.bytes())
    {
        h ^= u64::from(b);
        h = h.wrapping_mul(0x0100_0000_01b3);
    }
    format!("{h:016x}")
}

/// Human label for a watch: the plain keyword for `(?i)`+escaped literals, else the raw regex.
pub fn watch_label(title_regex: &str) -> (String, bool) {
    if let Some(rest) = title_regex.strip_prefix("(?i)") {
        let mut lit = String::new();
        let mut chars = rest.chars();
        while let Some(c) = chars.next() {
            if c == '\\' {
                if let Some(n) = chars.next() {
                    lit.push(n);
                }
            } else {
                lit.push(c);
            }
        }
        if regex::escape(&lit) == rest {
            return (lit, false);
        }
    }
    (title_regex.to_string(), true)
}

#[derive(Default)]
struct WatchAcc {
    matched: usize,
    in_stock: usize,
    deals: usize,
    products: BTreeSet<(String, String)>,
    stock_products: BTreeSet<(String, String)>,
    deal_products: BTreeSet<(String, String)>,
}

pub fn build(cfg: &Config, state: &State, alerts: Vec<AlertRecord>, rt: Runtime) -> Snapshot {
    let watches: Vec<(&Watch, String, Regex)> = cfg
        .watches
        .iter()
        .map(|w| {
            (
                w,
                watch_id(w),
                Regex::new(&w.title_regex).expect("validated by config"),
            )
        })
        .collect();
    let mut acc: BTreeMap<&str, WatchAcc> = BTreeMap::new();
    let mut products: BTreeMap<(String, String), ProductView> = BTreeMap::new();
    let mut totals = Totals::default();

    for (key, info) in &state.items {
        let Some((store, id)) = key.split_once(':') else {
            continue;
        };
        let (Some(vs), Ok(id)) = (state.variants.get(key), id.parse::<u64>()) else {
            continue;
        };
        let matching: Vec<&(&Watch, String, Regex)> = watches
            .iter()
            .filter(|(w, _, re)| w.store == store && re.is_match(&info.product_title))
            .collect();
        if matching.is_empty() {
            continue;
        }
        let under_cap = matching
            .iter()
            .any(|(w, ..)| w.max_price_cents.is_none_or(|c| vs.price_cents <= c));
        let cap_cents = if matching.iter().any(|(w, ..)| w.max_price_cents.is_none()) {
            None
        } else {
            matching
                .iter()
                .filter_map(|(w, ..)| w.max_price_cents)
                .max()
        };
        let deal = vs.available && under_cap;
        let pkey = (store.to_string(), info.handle.clone());
        for (w, wid, _) in &matching {
            // Per-watch counts use that watch's own cap, not the loosest one.
            let own_deal = vs.available && w.max_price_cents.is_none_or(|c| vs.price_cents <= c);
            let a = acc.entry(wid.as_str()).or_default();
            a.matched += 1;
            a.in_stock += usize::from(vs.available);
            a.deals += usize::from(own_deal);
            a.products.insert(pkey.clone());
            if vs.available {
                a.stock_products.insert(pkey.clone());
            }
            if own_deal {
                a.deal_products.insert(pkey.clone());
            }
        }
        totals.tracked += 1;
        totals.in_stock += usize::from(vs.available);
        totals.deals += usize::from(deal);

        let p = products.entry(pkey).or_insert_with(|| ProductView {
            id: format!("{store}/{}", info.handle),
            store: store.to_string(),
            handle: info.handle.clone(),
            title: info.product_title.clone(),
            url: info.url.clone(),
            image: None,
            watch_ids: Vec::new(),
            cap_cents,
            min_price_cents: 0,
            in_stock: 0,
            deals: 0,
            last_change_at: None,
            variants: Vec::new(),
        });
        if p.image.is_none() {
            p.image.clone_from(&info.image);
        }
        for (_, wid, _) in &matching {
            if !p.watch_ids.contains(wid) {
                p.watch_ids.push(wid.clone());
            }
        }
        p.in_stock += usize::from(vs.available);
        p.deals += usize::from(deal);
        p.last_change_at = [
            p.last_change_at,
            info.price_changed_at,
            info.stock_changed_at,
        ]
        .into_iter()
        .flatten()
        .max();
        p.variants.push(VariantView {
            id,
            title: info.variant_title.clone(),
            price_cents: vs.price_cents,
            available: vs.available,
            listed: info.listed,
            under_cap,
            prev_price_cents: info.prev_price_cents,
            price_changed_at: info.price_changed_at,
            stock_changed_at: info.stock_changed_at,
        });
    }

    let mut products: Vec<ProductView> = products.into_values().collect();
    for p in &mut products {
        p.variants.sort_by_key(|v| v.id);
        let live = p
            .variants
            .iter()
            .filter(|v| v.available)
            .map(|v| v.price_cents)
            .min();
        p.min_price_cents = live
            .or_else(|| p.variants.iter().map(|v| v.price_cents).min())
            .unwrap_or(0);
    }
    products.sort_by(|a, b| {
        (b.deals > 0)
            .cmp(&(a.deals > 0))
            .then(b.last_change_at.cmp(&a.last_change_at))
            .then((b.in_stock > 0).cmp(&(a.in_stock > 0)))
            .then(a.min_price_cents.cmp(&b.min_price_cents))
            .then(a.title.cmp(&b.title))
    });
    totals.products = products.len();
    totals.stock_products = products.iter().filter(|p| p.in_stock > 0).count();
    totals.deal_products = products.iter().filter(|p| p.deals > 0).count();
    totals.drops_7d = alerts
        .iter()
        .filter(|a| {
            matches!(a.event, Event::PriceDrop { .. }) && rt.now.saturating_sub(a.at) <= WEEK
        })
        .count();

    let watch_views = watches
        .iter()
        .map(|(w, id, _)| {
            let a = acc.remove(id.as_str()).unwrap_or_default();
            let (label, is_regex) = watch_label(&w.title_regex);
            WatchView {
                id: id.clone(),
                store: w.store.clone(),
                title_regex: w.title_regex.clone(),
                label,
                is_regex,
                max_price_cents: w.max_price_cents,
                matched: a.matched,
                in_stock: a.in_stock,
                deals: a.deals,
                products: a.products.len(),
                stock_products: a.stock_products.len(),
                deal_products: a.deal_products.len(),
            }
        })
        .collect();

    let last_results = state
        .last_sweep
        .as_ref()
        .map(|s| s.stores.as_slice())
        .unwrap_or_default();
    let stores = cfg
        .stores
        .iter()
        .map(|s| StoreView {
            name: s.name.clone(),
            base_url: s.base_url.clone(),
            watches: cfg.watches.iter().filter(|w| w.store == s.name).count(),
            last: last_results.iter().find(|r| r.name == s.name).cloned(),
        })
        .collect();

    Snapshot {
        now: rt.now,
        sweeping: rt.sweeping,
        every_minutes: rt.every_minutes,
        next_sweep_at: rt.next_sweep_at,
        discord: rt.discord,
        seeded: !state.variants.is_empty(),
        last_sweep: state.last_sweep.clone(),
        totals,
        stores,
        watches: watch_views,
        products,
        alerts: alerts.into_iter().take(RECENT_ALERTS).collect(),
    }
}
