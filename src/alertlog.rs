//! Append-only alert history (JSON lines) that feeds the dashboard's alert tape.
use crate::{diff::Event, run::Alert};
use anyhow::{Context, Result};
use serde::{Deserialize, Serialize};
use std::{
    fs::{self, OpenOptions},
    io::{ErrorKind, Write},
    path::Path,
};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AlertRecord {
    pub at: u64,
    pub event: Event,
    pub store: String,
    pub variant_id: u64,
    pub product_title: String,
    pub variant_title: String,
    pub url: String,
    #[serde(default)]
    pub image: Option<String>,
    pub price_cents: i64,
}

impl AlertRecord {
    pub fn from_alert(a: &Alert, at: u64) -> Self {
        Self {
            at,
            event: a.event.clone(),
            store: a.store.clone(),
            variant_id: a.variant_id,
            product_title: a.obs.product_title.clone(),
            variant_title: a.obs.variant_title.clone(),
            url: a.url.clone(),
            image: a.obs.image.clone(),
            price_cents: a.obs.price_cents,
        }
    }
}

pub fn append(path: &Path, records: &[AlertRecord]) -> Result<()> {
    if records.is_empty() {
        return Ok(());
    }
    let mut buf = String::new();
    for r in records {
        buf.push_str(&serde_json::to_string(r)?);
        buf.push('\n');
    }
    OpenOptions::new()
        .create(true)
        .append(true)
        .open(path)
        .and_then(|mut f| f.write_all(buf.as_bytes()))
        .with_context(|| format!("cannot append to {}", path.display()))
}

/// Every readable record, newest first. Unreadable lines are skipped, a missing file is empty.
pub fn read_all(path: &Path) -> Result<Vec<AlertRecord>> {
    let text = match fs::read_to_string(path) {
        Ok(t) => t,
        Err(e) if e.kind() == ErrorKind::NotFound => return Ok(Vec::new()),
        Err(e) => return Err(e).with_context(|| format!("cannot read {}", path.display())),
    };
    let mut out: Vec<AlertRecord> = text
        .lines()
        .filter_map(|l| serde_json::from_str(l).ok())
        .collect();
    out.reverse();
    Ok(out)
}
