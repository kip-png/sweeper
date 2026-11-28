#![deny(
    clippy::unwrap_used,
    clippy::panic,
    clippy::unimplemented,
    clippy::todo
)]
use clap::{Parser, Subcommand};
use std::{path::PathBuf, process::ExitCode, time::Duration};
use sweeper::{
    alert, config,
    engine::{self, Ctx, Mode},
    fetch::fetch_all_products,
    run::MAX_PAGES,
    server::{self, App, Paths},
    state::State,
};

#[derive(Parser)]
#[command(
    name = "sweeper",
    version,
    about = "Browserless Shopify stock/price sweeper"
)]
struct Cli {
    #[arg(long, global = true, default_value = "sweep.toml")]
    config: PathBuf,
    #[arg(long, global = true, default_value = "sweep-state.json")]
    state: PathBuf,
    /// Alert history (JSON lines) shown on the dashboard
    #[arg(long, global = true, default_value = "sweep-alerts.jsonl")]
    alerts: PathBuf,
    #[command(subcommand)]
    cmd: Cmd,
}

#[derive(Subcommand)]
enum Cmd {
    /// Sweep all stores; print alerts; send to Discord unless --dry-run
    Run {
        /// Print alerts only; do not send or save state
        #[arg(long)]
        dry_run: bool,
        /// Record current state without alerting (use on first run)
        #[arg(long, conflicts_with = "dry_run")]
        seed: bool,
    },
    /// Fetch one store and print product count and first five titles
    Probe { base_url: String },
    /// Run the local dashboard on 127.0.0.1
    Serve {
        #[arg(long, default_value_t = 8787)]
        port: u16,
        /// Also sweep automatically every N minutes (5 to 1440)
        #[arg(long, value_parser = clap::value_parser!(u64).range(5..=1440))]
        every: Option<u64>,
        /// Open the dashboard in your browser
        #[arg(long)]
        open: bool,
    },
}

const PAGE_DELAY: Duration = Duration::from_millis(500);
const WEBHOOK_ENV: &str = "SWEEP_DISCORD_WEBHOOK";

fn build_client() -> reqwest::Result<reqwest::Client> {
    reqwest::Client::builder()
        .timeout(Duration::from_secs(20))
        .user_agent(concat!("sweeper/", env!("CARGO_PKG_VERSION")))
        .redirect(reqwest::redirect::Policy::limited(3))
        .build()
}

#[tokio::main]
async fn main() -> ExitCode {
    let cli = Cli::parse();
    let client = match build_client() {
        Ok(c) => c,
        Err(e) => {
            eprintln!("client: {e}");
            return ExitCode::from(2);
        }
    };
    match cli.cmd {
        Cmd::Probe { base_url } => {
            match fetch_all_products(&client, &base_url, PAGE_DELAY, MAX_PAGES).await {
                Ok(ps) => {
                    println!("{} products", ps.len());
                    for p in ps.iter().take(5) {
                        println!("  {} ({} variants)", p.title, p.variants.len());
                    }
                    ExitCode::SUCCESS
                }
                Err(e) => {
                    eprintln!("probe failed: {e:#}");
                    ExitCode::from(1)
                }
            }
        }
        Cmd::Run { dry_run, seed } => {
            let cfg = match config::load(&cli.config) {
                Ok(c) => c,
                Err(e) => {
                    eprintln!("config: {e:#}");
                    return ExitCode::from(2);
                }
            };
            let mut state = match State::load(&cli.state) {
                Ok(s) => s,
                Err(e) => {
                    eprintln!("state: {e:#}");
                    return ExitCode::from(2);
                }
            };
            let mode = match (seed, dry_run) {
                (true, _) => Mode::Seed,
                (_, true) => Mode::DryRun,
                _ => Mode::Run,
            };
            let webhook = alert::resolve_webhook(std::env::var(WEBHOOK_ENV).ok(), &cfg);
            let ctx = Ctx {
                client: &client,
                page_delay: PAGE_DELAY,
                webhook: webhook.as_deref(),
                alert_log: Some(cli.alerts.as_path()),
            };
            let report = engine::execute(&ctx, &cfg, &mut state, mode).await;
            if mode == Mode::Seed {
                eprintln!(
                    "seeded {} variants; alerts suppressed",
                    state.variants.len()
                );
            }
            for a in &report.outcome.alerts {
                println!("{}", a.message);
            }
            if let Some(e) = &report.log_error {
                eprintln!("alert log: {e}");
            }
            if mode != Mode::DryRun
                && let Err(e) = state.save(&cli.state)
            {
                eprintln!("state save: {e:#}");
                return ExitCode::from(2);
            }
            if !report.outcome.failed_stores.is_empty() {
                eprintln!("failed stores: {}", report.outcome.failed_stores.join(", "));
            }
            if report.clean() {
                ExitCode::SUCCESS
            } else {
                ExitCode::from(1)
            }
        }
        Cmd::Serve { port, every, open } => {
            if let Err(e) = config::load(&cli.config) {
                eprintln!("config: {e:#}");
                return ExitCode::from(2);
            }
            let listener = match tokio::net::TcpListener::bind(("127.0.0.1", port)).await {
                Ok(l) => l,
                Err(e) => {
                    eprintln!("cannot listen on 127.0.0.1:{port}: {e}");
                    return ExitCode::from(2);
                }
            };
            let port = listener.local_addr().map_or(port, |a| a.port());
            let url = format!("http://127.0.0.1:{port}");
            let paths = Paths {
                config: cli.config,
                state: cli.state,
                alerts: cli.alerts,
            };
            let every = every.map(|m| Duration::from_secs(m * 60));
            let app = App::new(
                paths,
                client,
                PAGE_DELAY,
                every,
                port,
                std::env::var(WEBHOOK_ENV).ok(),
            );
            eprintln!("sweeper dashboard: {url}  (Ctrl-C to stop)");
            if open {
                let opener = if cfg!(target_os = "macos") {
                    "open"
                } else {
                    "xdg-open"
                };
                let _ = std::process::Command::new(opener).arg(&url).spawn();
            }
            match server::serve(listener, app).await {
                Ok(()) => ExitCode::SUCCESS,
                Err(e) => {
                    eprintln!("server: {e}");
                    ExitCode::from(1)
                }
            }
        }
    }
}
