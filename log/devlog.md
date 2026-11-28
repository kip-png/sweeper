# devlog

Append a terse entry per session: what landed, numbers, what is still open. Newest at the bottom.

## 2026-11-01 agent rules + build-enforced guardrails
- Landed: `AGENTS.md` (rules, layout, workflow, parallel-agent discipline), `scripts/gate.sh` (fmt + clippy -D warnings + test), `[lints]` in `Cargo.toml` (`unsafe_code = "forbid"`, clippy::all deny), `#![deny(clippy::unwrap_used, clippy::panic, ...)]` in `lib.rs` and `main.rs`, this devlog.
- Baseline before the change: clippy clean, 0 `unsafe`, 0 `unwrap()` in src, 4 `expect("reason")` for config-validated invariants (run.rs:61,107; view.rs:164; engine.rs:159). All kept.
- Pattern source: micrograd-rust (rules first, golden outputs, compiler as reviewer) and storytold/photocraft `AGENTS.md` (forbid unsafe, never panic, devlog, parallel agents).
- Still open: none in sweeper.
