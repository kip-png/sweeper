use anyhow::{Context, Result, bail};
use serde::{Deserialize, Serialize};
use std::{
    collections::BTreeMap,
    fs,
    path::Path,
    time::{SystemTime, UNIX_EPOCH},
};

pub const STATE_VERSION: u32 = 1;

pub fn unix_now() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0)
}

/// What the alert engine compares between sweeps.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct VariantState {
    pub price_cents: i64,
    pub available: bool,
}

/// Display metadata for the dashboard. Never consulted by the alert logic.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ItemInfo {
    pub handle: String,
    pub product_title: String,
    pub variant_title: String,
    pub url: String,
    #[serde(default)]
    pub image: Option<String>,
    pub first_seen: u64,
    pub last_seen: u64,
    /// false once the variant vanished from the store's public catalog.
    #[serde(default = "yes")]
    pub listed: bool,
    #[serde(default)]
    pub prev_price_cents: Option<i64>,
    #[serde(default)]
    pub price_changed_at: Option<u64>,
    #[serde(default)]
    pub stock_changed_at: Option<u64>,
}

fn yes() -> bool {
    true
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct StoreResult {
    pub name: String,
    pub ok: bool,
    pub products: usize,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub error: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SweepSummary {
    pub at: u64,
    pub mode: String,
    pub duration_ms: u64,
    pub alerts: usize,
    pub stores: Vec<StoreResult>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct State {
    pub version: u32,
    pub variants: BTreeMap<String, VariantState>,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub items: BTreeMap<String, ItemInfo>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub last_sweep: Option<SweepSummary>,
}

impl Default for State {
    fn default() -> Self {
        Self {
            version: STATE_VERSION,
            variants: BTreeMap::new(),
            items: BTreeMap::new(),
            last_sweep: None,
        }
    }
}

impl State {
    pub fn key(store: &str, variant_id: u64) -> String {
        format!("{store}:{variant_id}")
    }

    pub fn load(path: &Path) -> Result<Self> {
        if !path.exists() {
            return Ok(Self::default());
        }
        let s = fs::read_to_string(path)
            .with_context(|| format!("cannot read state {}", path.display()))?;
        let st: Self = serde_json::from_str(&s)
            .with_context(|| format!("corrupt state {}", path.display()))?;
        if st.version != STATE_VERSION {
            bail!(
                "state version {} unsupported (want {STATE_VERSION})",
                st.version
            );
        }
        Ok(st)
    }

    pub fn get(&self, store: &str, variant_id: u64) -> Option<&VariantState> {
        self.variants.get(&Self::key(store, variant_id))
    }

    pub fn set(&mut self, store: &str, variant_id: u64, v: VariantState) {
        self.variants.insert(Self::key(store, variant_id), v);
    }

    /// Put a variant back to how it was before this run (used when an alert
    /// could not be delivered, so the next run re-detects and retries it).
    pub fn restore(&mut self, store: &str, variant_id: u64, prev: Option<VariantState>) {
        match prev {
            Some(v) => self.set(store, variant_id, v),
            None => {
                self.variants.remove(&Self::key(store, variant_id));
            }
        }
    }

    /// Write tmp then rename: atomic on the same filesystem on macOS/Unix.
    pub fn save(&self, path: &Path) -> Result<()> {
        let tmp = path.with_extension("json.tmp");
        fs::write(&tmp, serde_json::to_string_pretty(self)?)
            .with_context(|| format!("cannot write {}", tmp.display()))?;
        fs::rename(&tmp, path).with_context(|| format!("cannot replace {}", path.display()))?;
        Ok(())
    }
}
