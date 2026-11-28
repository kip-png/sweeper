//! Local dashboard: embedded UI + a small JSON API. Binds 127.0.0.1 only.
use crate::{
    alert, alertlog,
    config::{self, Watch},
    engine::{self, Ctx, Mode, Report},
    shopify::parse_cents,
    state::{State, unix_now},
    view,
};
use axum::{
    Json, Router,
    extract::{Path as AxPath, Request, State as AxState},
    http::{HeaderName, Method, StatusCode, header},
    middleware::{self, Next},
    response::{IntoResponse, Response},
    routing::{delete, get, post},
};
use serde::{Deserialize, Serialize};
use std::{
    path::PathBuf,
    sync::{
        Arc,
        atomic::{AtomicBool, AtomicU64, Ordering::Relaxed},
    },
    time::Duration,
};
use tokio::{net::TcpListener, sync::Mutex};

const INDEX_HTML: &str = include_str!("../ui/index.html");
const APP_CSS: &str = include_str!("../ui/app.css");
const APP_JS: &str = include_str!("../ui/app.js");
const FONT_MONO: &[u8] = include_bytes!("../ui/fonts/martian-mono.woff2");
const FONT_SANS: &[u8] = include_bytes!("../ui/fonts/saira.woff2");
const CSP: &str = "default-src 'self'; img-src 'self' https: data:; style-src 'self'; script-src 'self'; \
                   font-src 'self'; connect-src 'self'; base-uri 'none'; form-action 'self'; object-src 'none'";
const BUSY: &str = "A sweep is already running. Try again in a moment.";

pub struct Paths {
    pub config: PathBuf,
    pub state: PathBuf,
    pub alerts: PathBuf,
}

pub struct App {
    pub paths: Paths,
    pub client: reqwest::Client,
    pub page_delay: Duration,
    pub every: Option<Duration>,
    /// The bound port, for the Host check that blocks DNS rebinding.
    pub port: u16,
    pub env_webhook: Option<String>,
    gate: Mutex<()>,
    sweeping: AtomicBool,
    next_sweep_at: AtomicU64,
}

impl App {
    pub fn new(
        paths: Paths,
        client: reqwest::Client,
        page_delay: Duration,
        every: Option<Duration>,
        port: u16,
        env_webhook: Option<String>,
    ) -> Arc<Self> {
        Arc::new(Self {
            paths,
            client,
            page_delay,
            every,
            port,
            env_webhook,
            gate: Mutex::new(()),
            sweeping: AtomicBool::new(false),
            next_sweep_at: AtomicU64::new(0),
        })
    }

    fn snapshot(&self) -> Result<view::Snapshot, ApiError> {
        let cfg = config::load(&self.paths.config).map_err(internal)?;
        let state = State::load(&self.paths.state).map_err(internal)?;
        let alerts = alertlog::read_all(&self.paths.alerts).map_err(internal)?;
        let rt = view::Runtime {
            now: unix_now(),
            sweeping: self.sweeping.load(Relaxed),
            every_minutes: self.every.map(|d| d.as_secs() / 60),
            next_sweep_at: Some(self.next_sweep_at.load(Relaxed)).filter(|t| *t > 0),
            discord: alert::resolve_webhook(self.env_webhook.clone(), &cfg).is_some(),
        };
        Ok(view::build(&cfg, &state, alerts, rt))
    }

    /// One full sweep. The very first sweep (empty state) records quietly instead of alerting.
    pub async fn sweep_now(&self) -> Result<String, ApiError> {
        let _gate = self.gate.try_lock().map_err(|_| conflict())?;
        let _busy = Busy::start(&self.sweeping);
        let cfg = config::load(&self.paths.config).map_err(internal)?;
        let mut state = State::load(&self.paths.state).map_err(internal)?;
        let mode = if state.variants.is_empty() {
            Mode::Seed
        } else {
            Mode::Run
        };
        let webhook = alert::resolve_webhook(self.env_webhook.clone(), &cfg);
        let ctx = Ctx {
            client: &self.client,
            page_delay: self.page_delay,
            webhook: webhook.as_deref(),
            alert_log: Some(&self.paths.alerts),
        };
        let report = engine::execute(&ctx, &cfg, &mut state, mode).await;
        state.save(&self.paths.state).map_err(internal)?;
        if let Some(e) = &report.log_error {
            eprintln!("alert log: {e}");
        }
        for a in &report.outcome.alerts {
            println!("{}", a.message);
        }
        Ok(sweep_notice(&report, state.variants.len()))
    }
}

fn sweep_notice(r: &Report, tracked: usize) -> String {
    let mut s = if r.mode == Mode::Seed {
        format!(
            "First reading saved quietly: {tracked} variants. From now on you only hear about changes."
        )
    } else {
        match r.outcome.alerts.len() {
            0 => "Sweep done. Nothing new.".to_string(),
            1 => "Sweep done. 1 alert.".to_string(),
            n => format!("Sweep done. {n} alerts."),
        }
    };
    if !r.outcome.failed_stores.is_empty() {
        s.push_str(&format!(
            " Couldn't reach {}.",
            r.outcome.failed_stores.join(", ")
        ));
    }
    if r.delivery_failed {
        s.push_str(" Discord didn't take some alerts; they retry next sweep.");
    }
    s
}

/// Marks the app as busy for as long as it lives, even if the work bails early.
struct Busy<'a>(&'a AtomicBool);

impl<'a> Busy<'a> {
    fn start(flag: &'a AtomicBool) -> Self {
        flag.store(true, Relaxed);
        Self(flag)
    }
}

impl Drop for Busy<'_> {
    fn drop(&mut self) {
        self.0.store(false, Relaxed);
    }
}

#[derive(Debug)]
pub struct ApiError(pub StatusCode, pub String);

impl IntoResponse for ApiError {
    fn into_response(self) -> Response {
        (self.0, Json(serde_json::json!({ "error": self.1 }))).into_response()
    }
}

fn internal(e: anyhow::Error) -> ApiError {
    ApiError(StatusCode::INTERNAL_SERVER_ERROR, format!("{e:#}"))
}

fn bad(msg: impl Into<String>) -> ApiError {
    ApiError(StatusCode::BAD_REQUEST, msg.into())
}

fn conflict() -> ApiError {
    ApiError(StatusCode::CONFLICT, BUSY.to_string())
}

#[derive(Serialize)]
pub struct Reply {
    pub notice: String,
    pub snapshot: view::Snapshot,
}

#[derive(Debug, Deserialize)]
pub struct NewWatch {
    pub store: String,
    pub query: String,
    #[serde(default)]
    pub regex: bool,
    #[serde(default)]
    pub max_price: Option<String>,
}

impl NewWatch {
    fn into_watch(self) -> Result<Watch, String> {
        let q = self.query.trim();
        if q.is_empty() {
            return Err("Type a keyword to watch for.".into());
        }
        if q.chars().count() > 120 {
            return Err("Keep the keyword under 120 characters.".into());
        }
        let title_regex = if self.regex {
            q.to_string()
        } else {
            format!("(?i){}", regex::escape(q))
        };
        let max_price_cents = match self
            .max_price
            .as_deref()
            .map(str::trim)
            .filter(|s| !s.is_empty())
        {
            None => None,
            Some(s) => Some(
                parse_cents(&s.trim_start_matches('$').replace(',', ""))
                    .ok_or("Max price should look like 249.99")?,
            ),
        };
        Ok(Watch {
            store: self.store,
            title_regex,
            max_price_cents,
        })
    }
}

pub fn router(app: Arc<App>) -> Router {
    Router::new()
        .route("/", get(index))
        .route(
            "/app.css",
            get(|| async { asset("text/css; charset=utf-8", APP_CSS) }),
        )
        .route(
            "/app.js",
            get(|| async { asset("text/javascript; charset=utf-8", APP_JS) }),
        )
        .route(
            "/fonts/martian-mono.woff2",
            get(|| async { font(FONT_MONO) }),
        )
        .route("/fonts/saira.woff2", get(|| async { font(FONT_SANS) }))
        .route("/api/snapshot", get(get_snapshot))
        .route("/api/sweep", post(post_sweep))
        .route("/api/watches", post(post_watch))
        .route("/api/watches/{id}", delete(delete_watch))
        .layer(middleware::from_fn_with_state(app.clone(), guard))
        .with_state(app)
}

/// Run the dashboard until Ctrl-C, plus the optional auto-sweep loop.
pub async fn serve(listener: TcpListener, app: Arc<App>) -> std::io::Result<()> {
    if let Some(every) = app.every {
        let a = app.clone();
        tokio::spawn(async move {
            loop {
                a.next_sweep_at.store(unix_now() + every.as_secs(), Relaxed);
                tokio::time::sleep(every).await;
                match a.sweep_now().await {
                    Ok(notice) => eprintln!("auto-sweep: {notice}"),
                    Err(e) => eprintln!("auto-sweep skipped: {}", e.1),
                }
            }
        });
    }
    axum::serve(listener, router(app))
        .with_graceful_shutdown(async {
            let _ = tokio::signal::ctrl_c().await;
        })
        .await
}

/// Only answer to our own origin (blocks DNS rebinding), and require a custom
/// header on writes (a cross-site form or fetch can't send one without CORS).
async fn guard(AxState(app): AxState<Arc<App>>, req: Request, next: Next) -> Response {
    let host = req
        .headers()
        .get(header::HOST)
        .and_then(|h| h.to_str().ok())
        .unwrap_or("");
    let port = app.port;
    if host != format!("127.0.0.1:{port}") && host != format!("localhost:{port}") {
        return (StatusCode::FORBIDDEN, "unexpected Host header").into_response();
    }
    if req.method() != Method::GET && !req.headers().contains_key("x-sweeper") {
        return (StatusCode::FORBIDDEN, "missing x-sweeper header").into_response();
    }
    next.run(req).await
}

fn asset(content_type: &'static str, body: &'static str) -> Response {
    (
        [
            (header::CONTENT_TYPE, content_type),
            (header::CACHE_CONTROL, "no-cache"),
        ],
        body,
    )
        .into_response()
}

fn font(bytes: &'static [u8]) -> Response {
    (
        [
            (header::CONTENT_TYPE, "font/woff2"),
            (header::CACHE_CONTROL, "public, max-age=604800"),
        ],
        bytes,
    )
        .into_response()
}

async fn index() -> Response {
    (
        [
            (header::CONTENT_TYPE, "text/html; charset=utf-8"),
            (header::CACHE_CONTROL, "no-cache"),
            (header::CONTENT_SECURITY_POLICY, CSP),
            (header::REFERRER_POLICY, "no-referrer"),
            (HeaderName::from_static("x-content-type-options"), "nosniff"),
        ],
        INDEX_HTML,
    )
        .into_response()
}

async fn get_snapshot(AxState(app): AxState<Arc<App>>) -> Result<Response, ApiError> {
    let snap = app.snapshot()?;
    Ok(([(header::CACHE_CONTROL, "no-store")], Json(snap)).into_response())
}

async fn post_sweep(AxState(app): AxState<Arc<App>>) -> Result<Json<Reply>, ApiError> {
    let notice = app.sweep_now().await?;
    Ok(Json(Reply {
        notice,
        snapshot: app.snapshot()?,
    }))
}

async fn post_watch(
    AxState(app): AxState<Arc<App>>,
    Json(req): Json<NewWatch>,
) -> Result<Json<Reply>, ApiError> {
    let _gate = app.gate.try_lock().map_err(|_| conflict())?;
    let watch = req.into_watch().map_err(bad)?;
    let cfg = config::add_watch(&app.paths.config, &watch).map_err(|e| bad(format!("{e:#}")))?;
    let _busy = Busy::start(&app.sweeping);
    let mut state = State::load(&app.paths.state).map_err(internal)?;
    let ctx = Ctx {
        client: &app.client,
        page_delay: app.page_delay,
        webhook: None,
        alert_log: None,
    };
    let notice = match engine::seed_new_only(&ctx, &cfg, &watch, &mut state).await {
        Ok(0) => "Watch added. Nothing matches yet, so the first match will alert.".to_string(),
        Ok(n) => {
            state.save(&app.paths.state).map_err(internal)?;
            format!("Watch added. {n} matching variants saved quietly; you'll hear about changes.")
        }
        Err(e) => format!(
            "Watch added, but {} didn't answer ({e:#}). Its current matches will alert on the next sweep.",
            watch.store
        ),
    };
    drop(_busy);
    Ok(Json(Reply {
        notice,
        snapshot: app.snapshot()?,
    }))
}

async fn delete_watch(
    AxState(app): AxState<Arc<App>>,
    AxPath(id): AxPath<String>,
) -> Result<Json<Reply>, ApiError> {
    let _gate = app.gate.try_lock().map_err(|_| conflict())?;
    let cfg = config::load(&app.paths.config).map_err(internal)?;
    let index = cfg
        .watches
        .iter()
        .position(|w| view::watch_id(w) == id)
        .ok_or_else(|| {
            ApiError(
                StatusCode::NOT_FOUND,
                "That watch is already gone.".to_string(),
            )
        })?;
    let cfg = config::remove_watch(&app.paths.config, index).map_err(|e| bad(format!("{e:#}")))?;
    let mut state = State::load(&app.paths.state).map_err(internal)?;
    if engine::prune_unwatched(&cfg, &mut state) > 0 {
        state.save(&app.paths.state).map_err(internal)?;
    }
    Ok(Json(Reply {
        notice: "Watch removed.".to_string(),
        snapshot: app.snapshot()?,
    }))
}
