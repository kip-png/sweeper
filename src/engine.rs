//! One sweep end to end: fetch, classify, deliver, log. Shared by `run` and the dashboard.
use crate::{
    alert::send_discord,
    alertlog::{self, AlertRecord},
    config::{Alerts, Config, Watch},
    run::{Outcome, sweep},
    state::{State, SweepSummary, unix_now},
};
use anyhow::{Context, Result, bail};
use regex::Regex;
use std::{path::Path, time::Duration, time::Instant};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Mode {
    /// Alert, deliver, log.
    Run,
    /// Alert to stdout only. The caller must not save state.
    DryRun,
    /// Record everything, alert nothing.
    Seed,
}

impl Mode {
    pub fn as_str(self) -> &'static str {
        match self {
            Mode::Run => "run",
            Mode::DryRun => "dry_run",
            Mode::Seed => "seed",
        }
    }
}

pub struct Ctx<'a> {
    pub client: &'a reqwest::Client,
    pub page_delay: Duration,
    pub webhook: Option<&'a str>,
    pub alert_log: Option<&'a Path>,
}

#[derive(Debug)]
pub struct Report {
    pub mode: Mode,
    pub outcome: Outcome,
    pub delivered: usize,
    pub delivery_failed: bool,
    pub log_error: Option<String>,
}

impl Report {
    pub fn clean(&self) -> bool {
        self.outcome.failed_stores.is_empty() && !self.delivery_failed
    }
}

pub async fn execute(ctx: &Ctx<'_>, cfg: &Config, state: &mut State, mode: Mode) -> Report {
    let started = Instant::now();
    let mut outcome = sweep(cfg, state, ctx.client, ctx.page_delay).await;
    if mode == Mode::Seed {
        outcome.alerts.clear();
    }
    let now = unix_now();
    let mut records = Vec::new();
    let mut delivery_failed = false;
    if mode == Mode::Run {
        for a in &outcome.alerts {
            if let Some(url) = ctx.webhook
                && let Err(e) = send_discord(ctx.client, url, &a.message).await
            {
                // Not delivered: roll back so the next run retries it.
                eprintln!("[{}] discord delivery failed, will retry: {e:#}", a.store);
                state.restore(&a.store, a.variant_id, a.prev);
                delivery_failed = true;
                continue;
            }
            records.push(AlertRecord::from_alert(a, now));
        }
    }
    let log_error = match ctx.alert_log {
        Some(path) => alertlog::append(path, &records)
            .err()
            .map(|e| format!("{e:#}")),
        None => None,
    };
    if mode != Mode::DryRun {
        state.last_sweep = Some(SweepSummary {
            at: now,
            mode: mode.as_str().to_string(),
            duration_ms: u64::try_from(started.elapsed().as_millis()).unwrap_or(u64::MAX),
            alerts: outcome.alerts.len(),
            stores: outcome.stores.clone(),
        });
    }
    Report {
        mode,
        delivered: records.len(),
        outcome,
        delivery_failed,
        log_error,
    }
}

/// Record a new watch's current matches without alerting. Only variants the
/// state has never seen are added, so a pending change on a variant another
/// watch already tracks still alerts on the next sweep. Returns how many were added.
pub async fn seed_new_only(
    ctx: &Ctx<'_>,
    cfg: &Config,
    watch: &Watch,
    state: &mut State,
) -> Result<usize> {
    let store = cfg
        .stores
        .iter()
        .find(|s| s.name == watch.store)
        .context("unknown store")?;
    let sub = Config {
        alerts: Alerts::default(),
        stores: vec![store.clone()],
        watches: vec![watch.clone()],
    };
    let mut scratch = state.clone();
    let out = sweep(&sub, &mut scratch, ctx.client, ctx.page_delay).await;
    if let Some(r) = out.stores.iter().find(|r| !r.ok) {
        bail!(
            "{}",
            r.error
                .clone()
                .unwrap_or_else(|| "fetch failed".to_string())
        );
    }
    let State {
        variants,
        mut items,
        ..
    } = scratch;
    let mut added = 0;
    for (key, v) in variants {
        if state.variants.contains_key(&key) {
            continue;
        }
        if let Some(info) = items.remove(&key) {
            state.items.insert(key.clone(), info);
        }
        state.variants.insert(key, v);
        added += 1;
    }
    Ok(added)
}

/// Drop tracked variants no current watch matches (judged by the stored product
/// title). Variants without stored metadata are kept, since they can't be judged.
pub fn prune_unwatched(cfg: &Config, state: &mut State) -> usize {
    let watches: Vec<(&str, Regex)> = cfg
        .watches
        .iter()
        .map(|w| {
            (
                w.store.as_str(),
                Regex::new(&w.title_regex).expect("validated by config"),
            )
        })
        .collect();
    let doomed: Vec<String> = state
        .items
        .iter()
        .filter(|(key, info)| {
            let store = key.split_once(':').map_or("", |(s, _)| s);
            !watches
                .iter()
                .any(|(s, re)| *s == store && re.is_match(&info.product_title))
        })
        .map(|(key, _)| key.clone())
        .collect();
    for key in &doomed {
        state.items.remove(key);
        state.variants.remove(key);
    }
    doomed.len()
}
