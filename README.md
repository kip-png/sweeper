# sweeper

**In plain words:** tell it which products you are waiting on and what you are willing to pay, and it checks the stores for you and speaks up only when something is new, back in stock, or cheaper. I run it on a schedule so I do not have to keep refreshing store pages.

It is here as an example of a small routine that runs without me and can be trusted to. The rules in [AGENTS.md](AGENTS.md) are the instructions I gave the AI coding agents that wrote it: every change needs a test, a store that fails to load is never read as "sold out", and secrets never get logged. The 57 tests run offline.

A single Rust binary that watches Shopify stores' public `products.json` and alerts only when something on your wish list is **NEW**, **RESTOCKED**, or has a **PRICE DROP**. No browser, no Python, no OpenSSL (TLS via rustls).

## Setup

```bash
cargo build --release
cp sweep.example.toml sweep.toml   # edit stores + watches
./target/release/sweeper probe https://www.filson.com   # sanity check a store
./target/release/sweeper run --seed                     # first run: record state, no alerts
```

## Daily use

```bash
./target/release/sweeper run --dry-run   # print alerts, send nothing, save nothing
./target/release/sweeper run             # print alerts, send to Discord, save state
```

Discord: set `SWEEP_DISCORD_WEBHOOK` (preferred) or `[alerts] discord_webhook` in `sweep.toml`. Mentions are disabled and the webhook URL is never logged. If a Discord send fails, that variant's state is rolled back so the next run retries it (at-least-once).

## Config

- `title_regex` matches the product title; `(?i)` = case-insensitive.
- `max_price_cents` is optional (`25000` = $250.00). Over-cap and sold-out items are still tracked, so a drop under the cap or a restock alerts correctly.
- With overlapping watches, a variant alerts once if any matching watch's cap allows it.

## Dashboard

```bash
./target/release/sweeper serve --open            # http://127.0.0.1:8787
./target/release/sweeper serve --every 30        # also auto-sweep every 30 minutes
```

A local page with a live radar of everything you track (closer to the center = cheaper against your cap; the dashed ring is the cap), deal/stock counts, your watches, a product grid with photos, and an alert tape that prints new arrivals, restocks and price drops.

- **Sweep now** (or press `S`) runs a full sweep. The very first sweep on an empty state records quietly instead of alerting.
- **Add watch** takes a store, a keyword (or a regex) and an optional max price. Its current matches are saved quietly, so you only hear about changes. The new `[[watches]]` entry is appended to `sweep.toml` with your comments and formatting left alone.
- **Remove** (two clicks) deletes the watch from `sweep.toml` and drops its tracked items.
- `/` focuses the filter box. Click a watch to filter the grid and dim the radar to that watch.

Safety: binds `127.0.0.1` only, rejects requests whose `Host` isn't the dashboard (DNS rebinding), requires an `x-sweeper` header on every write (cross-site forms can't send one), ships a strict Content-Security-Policy, and never sends the Discord webhook to the browser. Everything (HTML, CSS, JS, fonts) is compiled into the binary; the only outside requests the page makes are product photos from the stores' CDNs.

Run one scheduler at a time: either cron with `sweeper run`, or `sweeper serve --every N`. Both write the same state file.

Alert history lives in `sweep-alerts.jsonl` (change with `--alerts`).

## Credits

Fonts: Martian Mono and Saira, SIL Open Font License 1.1 (`ui/fonts/`). Icons: Phosphor Icons, MIT (`ui/icons/`).

## Rules it follows

- Unknown stock or unparseable prices are skipped, never treated as sold out.
- A failed store (HTTP error, bot wall, HTML page, partial pagination) leaves that store's state untouched.
- Exit codes: `0` ok, `1` a store failed or a Discord delivery failed, `2` config/state/client error.
- A tracked variant that vanishes from a store's catalog counts as unavailable, so its return alerts as a RESTOCK. An empty catalog is treated as a block, not a sellout.
- State lives in `sweep-state.json` (atomic write). Run one sweep at a time.

## Schedule (optional, not installed)

```
*/30 * * * * cd /path/to/sweeper && ./target/release/sweeper run >> sweep.log 2>&1
```

## Tests

`cargo test --locked`: offline, using local wiremock servers.
