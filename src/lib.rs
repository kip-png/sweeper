//! sweeper: browserless Shopify stock/price watcher with a local dashboard.
// Never panic on user data: a crash loses the sweep. `expect("reason")` is allowed only
// for invariants already validated elsewhere (see AGENTS.md).
#![deny(
    clippy::unwrap_used,
    clippy::panic,
    clippy::unimplemented,
    clippy::todo
)]
pub mod alert;
pub mod alertlog;
pub mod config;
pub mod diff;
pub mod engine;
pub mod fetch;
pub mod gate;
pub mod run;
pub mod server;
pub mod shopify;
pub mod state;
pub mod view;
