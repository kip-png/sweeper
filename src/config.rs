use anyhow::{Context, Result, bail};
use regex::Regex;
use serde::Deserialize;
use std::{collections::HashSet, fs, path::Path};
use toml_edit::{ArrayOfTables, DocumentMut, Item, Table, value};

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Config {
    #[serde(default)]
    pub alerts: Alerts,
    pub stores: Vec<Store>,
    #[serde(default)]
    pub watches: Vec<Watch>,
}

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Alerts {
    pub discord_webhook: Option<String>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Store {
    pub name: String,
    pub base_url: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Watch {
    pub store: String,
    pub title_regex: String,
    pub max_price_cents: Option<i64>,
}

pub fn parse_toml(s: &str) -> Result<Config> {
    let cfg: Config = toml::from_str(s).context("invalid config TOML")?;
    let mut names = HashSet::new();
    for st in &cfg.stores {
        if st.name.is_empty() || st.name.contains(':') {
            bail!(
                "store name must be non-empty and contain no ':' ({:?})",
                st.name
            );
        }
        if !names.insert(st.name.as_str()) {
            bail!("duplicate store name: {}", st.name);
        }
        if !(st.base_url.starts_with("https://") || st.base_url.starts_with("http://")) {
            bail!(
                "store {} base_url must start with http:// or https://",
                st.name
            );
        }
    }
    for w in &cfg.watches {
        if !names.contains(w.store.as_str()) {
            bail!("watch references unknown store: {}", w.store);
        }
        if let Err(e) = Regex::new(&w.title_regex) {
            bail!("bad title_regex for store {}: {e}", w.store);
        }
        if w.max_price_cents.is_some_and(|c| c < 0) {
            bail!("max_price_cents must be >= 0 for store {}", w.store);
        }
    }
    Ok(cfg)
}

pub fn load(path: &Path) -> Result<Config> {
    let s = fs::read_to_string(path)
        .with_context(|| format!("cannot read config {}", path.display()))?;
    parse_toml(&s)
}

/// Append a `[[watches]]` table, keeping the rest of the file (comments included) as written.
pub fn add_watch(path: &Path, w: &Watch) -> Result<Config> {
    let (text, cfg) = read(path)?;
    if cfg.watches.iter().any(|x| x == w) {
        bail!("that watch already exists");
    }
    let mut doc = editable(&text)?;
    let mut t = Table::new();
    t["store"] = value(w.store.as_str());
    t["title_regex"] = value(w.title_regex.as_str());
    if let Some(c) = w.max_price_cents {
        t["max_price_cents"] = value(c);
    }
    match doc.get_mut("watches") {
        None => {
            let mut arr = ArrayOfTables::new();
            arr.push(t);
            doc.insert("watches", Item::ArrayOfTables(arr));
        }
        Some(item) => item
            .as_array_of_tables_mut()
            .context("`watches` must be written as [[watches]] tables to edit it here")?
            .push(t),
    }
    write_validated(path, &doc.to_string())
}

/// Remove the watch at `index` (the order watches appear in the file).
pub fn remove_watch(path: &Path, index: usize) -> Result<Config> {
    let (text, cfg) = read(path)?;
    if index >= cfg.watches.len() {
        bail!("no watch at index {index}");
    }
    let mut doc = editable(&text)?;
    doc.get_mut("watches")
        .and_then(Item::as_array_of_tables_mut)
        .context("`watches` must be written as [[watches]] tables to edit it here")?
        .remove(index);
    write_validated(path, &doc.to_string())
}

fn read(path: &Path) -> Result<(String, Config)> {
    let text = fs::read_to_string(path)
        .with_context(|| format!("cannot read config {}", path.display()))?;
    let cfg = parse_toml(&text)?;
    Ok((text, cfg))
}

fn editable(text: &str) -> Result<DocumentMut> {
    text.parse::<DocumentMut>()
        .context("config is not editable TOML")
}

/// Never write a config that would not load back.
fn write_validated(path: &Path, text: &str) -> Result<Config> {
    let cfg = parse_toml(text).context("edit would produce an invalid config")?;
    let tmp = path.with_extension("toml.tmp");
    fs::write(&tmp, text).with_context(|| format!("cannot write {}", tmp.display()))?;
    fs::rename(&tmp, path).with_context(|| format!("cannot replace {}", path.display()))?;
    Ok(cfg)
}
