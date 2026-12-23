//! The link between the OpenMouse control panel and the mouse.
#![allow(dead_code)]

mod hid;

/// `hid.rs` takes these locks so that the Bridge's own native drivers stay off a device the panel is using. There are
/// no such drivers here, so they are plain locks.
pub(crate) mod drivers {
    use std::sync::{Mutex, MutexGuard};
    static DEVICE_ACCESS: Mutex<()> = Mutex::new(());
    pub(crate) fn device_access() -> MutexGuard<'static, ()> { DEVICE_ACCESS.lock().unwrap_or_else(|p| p.into_inner()) }
    pub(crate) fn manual_report_access(_vendor_id: u16) -> Result<MutexGuard<'static, ()>, std::convert::Infallible> { Ok(device_access()) }
}

use axum::{
    Json, Router,
    body::Body,
    extract::{Request, WebSocketUpgrade},
    http::{HeaderMap, HeaderValue, StatusCode, header},
    middleware::{self, Next},
    response::{IntoResponse, Response},
    routing::{get, put},
};
use serde_json::{Value, json};
use std::sync::{Arc, Mutex, OnceLock};
use std::time::Instant;

pub const PORT: u16 = 17846;
pub const BRIDGE_VERSION: &str = "1.0.5";

pub type Asset = (&'static str, &'static [u8], bool);

struct Running { stop: tokio::sync::oneshot::Sender<()>, thread: std::thread::JoinHandle<()> }
static RUNNING: Mutex<Option<Running>> = Mutex::new(None);
static STARTED: OnceLock<Instant> = OnceLock::new();

pub fn is_running() -> bool { RUNNING.lock().unwrap_or_else(|p| p.into_inner()).is_some() }
pub fn url() -> String { format!("http://127.0.0.1:{PORT}/") }
pub fn hid_devices() -> Result<Vec<String>, String> {
    let api = hidapi::HidApi::new().map_err(|e| e.to_string())?;
    let mut seen = std::collections::BTreeSet::new();
    for d in api.device_list() {
        seen.insert(format!("{:04x}:{:04x} {}", d.vendor_id(), d.product_id(), d.product_string().unwrap_or("").trim()));
    }
    Ok(seen.into_iter().collect())
}

pub fn open_devices() -> usize { hid::active_devices().len() }
pub fn panel_connected() -> bool { hid::client_session_active() }

pub fn start(assets: &'static [Asset]) -> Result<(), String> {
    let mut running = RUNNING.lock().unwrap_or_else(|p| p.into_inner());
    if running.is_some() { return Ok(()); }
    let listener = std::net::TcpListener::bind(("127.0.0.1", PORT)).map_err(|e| {
        if e.kind() == std::io::ErrorKind::AddrInUse { "Port 17846 is in use: OpenMouse Bridge (or a second Event Horizon) is already running. Close it and try again.".to_owned() } else { format!("Could not open port {PORT}: {e}") }
    })?;
    listener.set_nonblocking(true).map_err(|e| e.to_string())?;
    let (stop, stopped) = tokio::sync::oneshot::channel::<()>();
    STARTED.get_or_init(Instant::now);
    let thread = std::thread::Builder::new().name("omlink".into()).spawn(move || {
        let Ok(rt) = tokio::runtime::Builder::new_multi_thread().worker_threads(2).enable_all().build() else { return };
        rt.block_on(async move {
            let Ok(listener) = tokio::net::TcpListener::from_std(listener) else { return };
            let _ = axum::serve(listener, router(assets)).with_graceful_shutdown(async { let _ = stopped.await; }).await;
        });
        rt.shutdown_timeout(std::time::Duration::from_millis(500));
    }).map_err(|e| e.to_string())?;
    *running = Some(Running { stop, thread });
    Ok(())
}

pub fn stop() {
    let running = RUNNING.lock().unwrap_or_else(|p| p.into_inner()).take();
    if let Some(r) = running { let _ = r.stop.send(()); let _ = r.thread.join(); }
}

fn router(assets: &'static [Asset]) -> Router {
    let ok = || async { Json(json!({ "ok": true })) };
    let empty = || async { Json(json!([])) };
    Router::new()
        .route("/v1/hid", get(hid_upgrade))
        .route("/v1/status", get(status))
        .route("/v1/handshake", put(ok))
        .route("/v1/games", get(empty))
        .route("/v1/custom-games", get(empty).put(ok))
        .route("/v1/local-applications", get(empty).put(ok))
        .route("/v1/applications", get(empty))
        .route("/v1/running-applications", get(empty))
        .route("/v1/profiles", get(empty).put(ok))
        .route("/v1/default-profile", get(|| async { Json(Value::Null) }).put(ok))
        .route("/v1/battery", put(ok))
        .route("/v1/autostart", put(ok))
        .route("/v1/panel", put(ok))
        .fallback(move |request: Request| async move { serve_asset(assets, request.uri().path()) })
        .layer(middleware::from_fn(gate))
}

async fn gate(request: Request, next: Next) -> Response {
    let headers = request.headers();
    let host_ok = headers.get(header::HOST).and_then(|h| h.to_str().ok()).is_some_and(|h| h == format!("127.0.0.1:{PORT}") || h == format!("localhost:{PORT}"));
    if !host_ok { return StatusCode::FORBIDDEN.into_response(); }
    if let Some(origin) = headers.get(header::ORIGIN) {
        let o = origin.to_str().unwrap_or("");
        if o != format!("http://127.0.0.1:{PORT}") && o != format!("http://localhost:{PORT}") { return StatusCode::FORBIDDEN.into_response(); }
    }
    next.run(request).await
}

async fn hid_upgrade(ws: WebSocketUpgrade, _headers: HeaderMap) -> Response {
    ws.on_upgrade(hid::serve)
}

async fn status() -> Json<Value> {
    Json(json!({
        "version": BRIDGE_VERSION,
        "platform": if cfg!(windows) { "windows" } else if cfg!(target_os = "macos") { "macos" } else { "linux" },
        "linuxDistribution": Value::Null,
        "uptimeSeconds": STARTED.get().map(|s| s.elapsed().as_secs()).unwrap_or(0),
        "activeGames": [],
        "trackedGameCount": 0,
        "batteryThresholdPercent": 20,
        "autostartEnabled": false,
        "foregroundApplication": Value::Null,
        "activeProfile": Value::Null,
        "visibleApplicationCount": 0,
        "profileCount": 0,
        "clientConnected": hid::client_session_active(),
    }))
}

fn mime(path: &str) -> &'static str {
    match path.rsplit('.').next().unwrap_or("") {
        "html" => "text/html; charset=utf-8", "js" | "mjs" => "text/javascript; charset=utf-8", "css" => "text/css; charset=utf-8",
        "json" | "webmanifest" | "map" => "application/json", "svg" => "image/svg+xml", "png" => "image/png", "jpg" | "jpeg" => "image/jpeg",
        "webp" => "image/webp", "avif" => "image/avif", "gif" => "image/gif", "ico" => "image/x-icon", "woff2" => "font/woff2", "woff" => "font/woff",
        "ttf" => "font/ttf", "wasm" => "application/wasm", "txt" => "text/plain; charset=utf-8", _ => "application/octet-stream",
    }
}

fn serve_asset(assets: &'static [Asset], path: &str) -> Response {
    let wanted = path.trim_start_matches('/');
    let wanted = if wanted.is_empty() { "index.html" } else { wanted };
    // no service worker: the panel must always be the copy this build carries, never a cached older one
    if wanted == "sw.js" || wanted.starts_with("v1/") { return StatusCode::NOT_FOUND.into_response(); }
    let found = assets.iter().find(|(p, _, _)| *p == wanted)
        .or_else(|| if wanted.contains('.') { None } else { assets.iter().find(|(p, _, _)| *p == "index.html") });
    match found {
        Some((p, bytes, gz)) => {
            let mut r = Response::new(Body::from(*bytes));
            if *gz { r.headers_mut().insert(header::CONTENT_ENCODING, HeaderValue::from_static("gzip")); }
            r.headers_mut().insert(header::CONTENT_TYPE, HeaderValue::from_static(mime(p)));
            r.headers_mut().insert(header::CACHE_CONTROL, HeaderValue::from_static("no-store"));
            r
        }
        None => StatusCode::NOT_FOUND.into_response(),
    }
}

#[allow(unused)]
fn _keep(_: Arc<()>) {}
