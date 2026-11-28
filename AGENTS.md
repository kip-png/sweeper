# AGENTS.md: rules for AI agents and contributors

sweeper is a single Rust binary that watches Shopify stores' public `products.json` and alerts on NEW, RESTOCK and PRICE DROP. No browser, no Python, no OpenSSL. Read this file first, then `README.md`, then `log/devlog.md` (the "Still open" bullets of the latest entry).

This repo is also my **template for other Rust tools**. Copy these rules, the `[lints]` block in `Cargo.toml`, `scripts/gate.sh` and `log/devlog.md` into the next project before writing code.

## 1. Rules (read before any code)

1. **The gate is `scripts/gate.sh`.** Run it after every change: `cargo fmt --check`, `cargo clippy --all-targets -D warnings`, `cargo test`. Red gate = not done. Never commit on a red gate.
2. **No `unsafe`.** `unsafe_code = "forbid"` in `Cargo.toml`. There is no exception in this crate. If a dependency needs it, pick another dependency.
3. **Never panic on data.** `clippy::unwrap_used` and `clippy::panic` are denied in `src/`. Bad config, a bot wall, a malformed `products.json`, a full disk or a dead webhook must produce an error the user can act on, not a crash. `expect("reason")` is allowed only for invariants that were already validated upstream (the four existing uses say where). Tests may unwrap.
4. **A failed store leaves its state untouched.** Unknown stock or unparseable prices are skipped, never treated as sold out. An empty catalog is a block, not a sellout. These rules exist because a false RESTOCK or a lost watch is worse than a missed sweep.
5. **Tests with every change.** New behaviour gets a test in `tests/` (one file per module, HTTP mocked with wiremock, never the live network). Changing alert semantics requires updating the matching `tests/diff.rs` or `tests/engine.rs` case first, so the test fails before the fix.
6. **Secrets never leave the process.** The Discord webhook is read from `SWEEP_DISCORD_WEBHOOK` or `sweep.toml`, never logged, never sent to the dashboard, never committed. `sweep.toml` and `sweep-state.json` are gitignored; `sweep.example.toml` is the only config that ships.
7. **Dashboard is local only.** Binds `127.0.0.1`, rejects foreign `Host`, requires the `x-sweeper` header on writes, strict CSP. Do not add CORS, do not bind `0.0.0.0`, do not add remote assets beyond store CDN product photos.
8. **Small steps, green tree.** One module at a time, gate after each. Sessions can end abruptly (crashes, context limits); the devlog plus a green tree is how the next agent picks up.
9. **Preserve originals.** Never rewrite `sweep-state.json` by hand. State writes are atomic in `state.rs`; keep them that way.

## 2. Layout

```
src/
  config.rs    parse + validate sweep.toml (regexes compiled here; downstream may expect())
  shopify.rs   products.json model
  fetch.rs     paginated fetch, bot-wall detection, per-store failure isolation
  gate.rs      watch matching (title regex, price cap)
  diff.rs      old state vs new fetch -> NEW / RESTOCK / PRICE DROP
  state.rs     sweep-state.json, atomic write
  alert.rs     Discord webhook, at-least-once with rollback on failure
  alertlog.rs  sweep-alerts.jsonl history
  run.rs       one sweep: fetch -> gate -> diff -> alert -> save
  engine.rs    scheduler + shared Ctx for CLI and server
  server.rs    axum dashboard (127.0.0.1 only), embedded ui/
  view.rs      dashboard JSON views
  main.rs      clap CLI: probe | run | serve
tests/         one file per module + cli.rs + sweep.rs end-to-end; fixtures/ holds canned products.json
ui/            HTML/CSS/JS/fonts/icons compiled into the binary (include_str!/include_bytes!)
scripts/gate.sh
log/devlog.md
```

Dependency direction: `config`/`shopify` depend on nothing in the crate; `run` depends on everything below it; `server` and `main` depend on `engine`. Do not make lower modules import `server` or `engine`.

## 3. Workflow

1. Read `log/devlog.md` latest entry.
2. `./scripts/gate.sh` to confirm the tree is green before touching it.
3. Make the change in small steps, gate after each.
4. Append a terse devlog entry: what landed, test count, what is still open.
5. Commit with a conventional prefix (`feat:`, `fix:`, `docs:`, `test:`, `chore:`).

## 4. Parallel agents

- Use your own target dir: `CARGO_TARGET_DIR=target/agent-<name> ./scripts/gate.sh`. Avoids the Cargo build lock.
- Edit only the module you own. `lib.rs`, `main.rs`, `Cargo.toml` and `engine.rs` are shared: surgical edits only, re-read before editing.
- Delete `target/agent-*` when finished (each is a few GB).

## 5. Conventions

- Rust 2024 edition, rustfmt defaults, no `#[allow]` without a one-line reason next to it.
- Prices are integer cents (`max_price_cents`), never floats.
- Exit codes: `0` ok, `1` a store or Discord delivery failed, `2` config/state/client error. Keep them; cron depends on them.
- Fonts and icons in `ui/` are OFL / MIT; keep their license files next to them and credit new ones in `README.md`.
