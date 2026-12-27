use std::collections::HashMap;
use std::io;
use std::net::{IpAddr, SocketAddr, UdpSocket};
use std::path::{Component, Path, PathBuf};
use std::sync::atomic::{AtomicU64, AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::{Instant, SystemTime, UNIX_EPOCH};

use axum::body::Body;
use axum::extract::{ConnectInfo, DefaultBodyLimit, Query, Request, State};
use axum::http::{HeaderMap, HeaderValue, StatusCode, header};
use axum::middleware::{self, Next};
use axum::response::{IntoResponse, Response};
use axum::routing::{get, post, put};
use axum::{Json, Router};
use futures_util::StreamExt;
use rand::distr::{Alphanumeric, SampleString};
use serde::{Deserialize, Serialize};
use serde_json::json;
use tokio::io::AsyncWriteExt;
use tokio::sync::oneshot;
use tokio_util::io::ReaderStream;

use crate::logging::TransferLogger;

const INDEX_HTML: &str = include_str!("../static/index.html");
const STYLES_CSS: &str = include_str!("../static/styles.css");
const SCRIPTS_JS: &str = include_str!("../static/scripts.js");
const MAX_AUTH_FAILURES: usize = 10;
const AUTH_WINDOW_SECONDS: u64 = 60;

#[derive(Debug, Clone)]
pub struct ServerConfig {
    pub root: PathBuf,
    pub bind: IpAddr,
    pub port: u16,
    pub token: String,
    pub readonly: bool,
    pub logger: Option<TransferLogger>,
}

#[derive(Debug, Default)]
pub struct TransferStats {
    pub active_uploads: AtomicUsize,
    pub active_downloads: AtomicUsize,
    pub uploaded_bytes: AtomicU64,
    pub downloaded_bytes: AtomicU64,
    pub upload_count: AtomicU64,
    pub download_count: AtomicU64,
}

impl TransferStats {
    fn snapshot(&self) -> StatsSnapshot {
        StatsSnapshot {
            active_uploads: self.active_uploads.load(Ordering::Relaxed),
            active_downloads: self.active_downloads.load(Ordering::Relaxed),
            uploaded_bytes: self.uploaded_bytes.load(Ordering::Relaxed),
            downloaded_bytes: self.downloaded_bytes.load(Ordering::Relaxed),
            upload_count: self.upload_count.load(Ordering::Relaxed),
            download_count: self.download_count.load(Ordering::Relaxed),
        }
    }
}

#[derive(Serialize)]
struct StatsSnapshot {
    active_uploads: usize,
    active_downloads: usize,
    uploaded_bytes: u64,
    downloaded_bytes: u64,
    upload_count: u64,
    download_count: u64,
}

pub struct ServerHandle {
    root: PathBuf,
    bind_addr: SocketAddr,
    token: String,
    stats: Arc<TransferStats>,
    logger: Option<TransferLogger>,
    shutdown_tx: Option<oneshot::Sender<()>>,
    join: Option<thread::JoinHandle<Result<(), String>>>,
}

impl ServerHandle {
    pub fn root(&self) -> &Path {
        &self.root
    }

    pub fn port(&self) -> u16 {
        self.bind_addr.port()
    }

    pub fn bind_addr(&self) -> SocketAddr {
        self.bind_addr
    }

    pub fn token(&self) -> &str {
        &self.token
    }

    pub fn stats(&self) -> Arc<TransferStats> {
        Arc::clone(&self.stats)
    }

    pub fn logger(&self) -> Option<TransferLogger> {
        self.logger.clone()
    }

    pub fn stop(&mut self) {
        let was_running = self.shutdown_tx.is_some() || self.join.is_some();
        if let Some(tx) = self.shutdown_tx.take() {
            let _ = tx.send(());
        }
        if let Some(join) = self.join.take() {
            let _ = join.join();
        }
        if was_running && let Some(logger) = &self.logger {
            logger.info(
                "server_stopped",
                json!({
                    "root": self.root.display().to_string(),
                    "bind": self.bind_addr.to_string(),
                }),
            );
        }
    }
}

impl Drop for ServerHandle {
    fn drop(&mut self) {
        if let Some(tx) = self.shutdown_tx.take() {
            let _ = tx.send(());
        }
    }
}

pub fn default_share_dir() -> PathBuf {
    dirs::download_dir()
        .or_else(dirs::home_dir)
        .unwrap_or_else(|| PathBuf::from("."))
        .join("OpenDrop")
}

pub fn generate_token() -> String {
    Alphanumeric.sample_string(&mut rand::rng(), 24)
}

/// Best-effort primary LAN IPv4 address. Connecting a UDP socket does not
/// send packets; it only asks the OS which local interface would be used.
pub fn lan_ip() -> IpAddr {
    UdpSocket::bind("0.0.0.0:0")
        .and_then(|socket| {
            socket.connect("192.0.2.1:80")?;
            socket.local_addr()
        })
        .map(|addr| addr.ip())
        .unwrap_or(IpAddr::from([127, 0, 0, 1]))
}

pub fn start_server(config: ServerConfig) -> Result<ServerHandle, String> {
    let logger = config.logger.clone();
    let result = start_server_inner(config);
    if let Err(error) = &result
        && let Some(logger) = logger
    {
        logger.error("server_start_failed", json!({ "error": error }));
    }
    result
}

fn start_server_inner(config: ServerConfig) -> Result<ServerHandle, String> {
    std::fs::create_dir_all(&config.root)
        .map_err(|e| format!("create shared folder {}: {e}", config.root.display()))?;
    let root = config
        .root
        .canonicalize()
        .map_err(|e| format!("resolve shared folder {}: {e}", config.root.display()))?;
    let listener = std::net::TcpListener::bind((config.bind, config.port))
        .map_err(|e| format!("bind {}:{}: {e}", config.bind, config.port))?;
    listener
        .set_nonblocking(true)
        .map_err(|e| format!("configure listener: {e}"))?;
    let bind_addr = listener
        .local_addr()
        .map_err(|e| format!("read listener address: {e}"))?;

    let state = Arc::new(AppState {
        root: root.clone(),
        token: config.token.clone(),
        readonly: config.readonly,
        stats: Arc::new(TransferStats::default()),
        logger: config.logger.clone(),
        auth: AuthGate::default(),
        started_at: unix_seconds(),
    });
    let stats = Arc::clone(&state.stats);
    let (shutdown_tx, shutdown_rx) = oneshot::channel::<()>();
    let thread_state = Arc::clone(&state);
    let join = thread::Builder::new()
        .name("open-drop-server".into())
        .spawn(move || {
            let runtime = tokio::runtime::Builder::new_multi_thread()
                .enable_all()
                .build()
                .map_err(|e| format!("start tokio runtime: {e}"))?;
            runtime.block_on(async move {
                let listener = tokio::net::TcpListener::from_std(listener)
                    .map_err(|e| format!("prepare listener: {e}"))?;
                let logger = thread_state.logger.clone();
                let app = router(thread_state);
                let result = axum::serve(
                    listener,
                    app.into_make_service_with_connect_info::<SocketAddr>(),
                )
                .with_graceful_shutdown(async move {
                    let _ = shutdown_rx.await;
                })
                .await
                .map_err(|e| format!("server error: {e}"));
                if let Err(error) = &result
                    && let Some(logger) = logger
                {
                    logger.error("server_error", json!({ "error": error }));
                }
                result
            })
        })
        .map_err(|e| format!("spawn server thread: {e}"))?;

    if let Some(logger) = &config.logger {
        logger.info(
            "server_started",
            json!({
                "root": root.display().to_string(),
                "bind": bind_addr.to_string(),
                "readonly": config.readonly,
            }),
        );
    }

    Ok(ServerHandle {
        root,
        bind_addr,
        token: config.token,
        stats,
        logger: config.logger,
        shutdown_tx: Some(shutdown_tx),
        join: Some(join),
    })
}

struct AppState {
    root: PathBuf,
    token: String,
    readonly: bool,
    stats: Arc<TransferStats>,
    logger: Option<TransferLogger>,
    auth: AuthGate,
    started_at: u64,
}

#[derive(Default)]
struct AuthGate {
    failures: Mutex<HashMap<IpAddr, Vec<Instant>>>,
}

impl AuthGate {
    fn throttled(&self, ip: IpAddr) -> bool {
        let mut failures = match self.failures.lock() {
            Ok(guard) => guard,
            Err(poisoned) => poisoned.into_inner(),
        };
        let cutoff = Instant::now()
            .checked_sub(std::time::Duration::from_secs(AUTH_WINDOW_SECONDS))
            .unwrap_or_else(Instant::now);
        if let Some(list) = failures.get_mut(&ip) {
            list.retain(|at| *at > cutoff);
            return list.len() >= MAX_AUTH_FAILURES;
        }
        false
    }

    fn record_failure(&self, ip: IpAddr) {
        let mut failures = match self.failures.lock() {
            Ok(guard) => guard,
            Err(poisoned) => poisoned.into_inner(),
        };
        failures.entry(ip).or_default().push(Instant::now());
    }

    fn clear(&self, ip: IpAddr) {
        if let Ok(mut failures) = self.failures.lock() {
            failures.remove(&ip);
        }
    }
}

fn token_eq(a: &str, b: &str) -> bool {
    let a = a.as_bytes();
    let b = b.as_bytes();
    if a.len() != b.len() {
        return false;
    }
    a.iter()
        .zip(b.iter())
        .fold(0u8, |acc, (left, right)| acc | (left ^ right))
        == 0
}

async fn security_headers(req: Request, next: Next) -> Response {
    let mut response = next.run(req).await;
    let headers = response.headers_mut();
    headers.insert(
        "x-content-type-options",
        HeaderValue::from_static("nosniff"),
    );
    headers.insert("referrer-policy", HeaderValue::from_static("no-referrer"));
    headers.insert("x-frame-options", HeaderValue::from_static("DENY"));
    response
}

async fn auth_gate(
    State(state): State<Arc<AppState>>,
    ConnectInfo(addr): ConnectInfo<SocketAddr>,
    Query(params): Query<HashMap<String, String>>,
    headers: HeaderMap,
    req: Request,
    next: Next,
) -> Response {
    let path = req.uri().path();
    if !path.starts_with("/api/") || path == "/api/health" {
        return next.run(req).await;
    }
    let ip = addr.ip();
    if state.auth.throttled(ip) {
        if let Some(logger) = &state.logger {
            logger.warning("auth_throttled", json!({ "client": ip.to_string() }));
        }
        return (
            StatusCode::TOO_MANY_REQUESTS,
            "too many failed pairing attempts; retry later",
        )
            .into_response();
    }
    let provided = params
        .get("token")
        .cloned()
        .or_else(|| {
            headers
                .get("x-open-drop-token")
                .and_then(|value| value.to_str().ok())
                .map(str::to_string)
        })
        .unwrap_or_default();
    if token_eq(&provided, &state.token) {
        state.auth.clear(ip);
        next.run(req).await
    } else {
        state.auth.record_failure(ip);
        if let Some(logger) = &state.logger {
            logger.warning("auth_failed", json!({ "client": ip.to_string() }));
        }
        (StatusCode::UNAUTHORIZED, "invalid pairing token").into_response()
    }
}

async fn request_log(
    State(state): State<Arc<AppState>>,
    ConnectInfo(addr): ConnectInfo<SocketAddr>,
    req: Request,
    next: Next,
) -> Response {
    let method = req.method().as_str().to_string();
    let path = req.uri().path().to_string();
    let started = Instant::now();
    let response = next.run(req).await;
    let status = response.status();
    let auth_rejection = matches!(
        status,
        StatusCode::UNAUTHORIZED | StatusCode::TOO_MANY_REQUESTS
    ) && path.starts_with("/api/");
    if auth_rejection || status.is_success() {
        return response;
    }
    if let Some(logger) = &state.logger {
        let fields = json!({
            "client": addr.ip().to_string(),
            "method": method,
            "path": path,
            "status": status.as_u16(),
            "elapsed_ms": started.elapsed().as_millis() as u64,
        });
        if status.is_server_error() {
            logger.error("http_request_failed", fields);
        } else {
            logger.warning("http_request_failed", fields);
        }
    }
    response
}

fn router(state: Arc<AppState>) -> Router {
    Router::new()
        .route("/", get(index_handler))
        .route("/styles.css", get(styles_handler))
        .route("/scripts.js", get(scripts_handler))
        .route("/api/health", get(health_handler))
        .route("/api/info", get(info_handler))
        .route("/api/list", get(list_handler))
        .route("/api/upload", put(upload_handler))
        .route("/api/download", get(download_handler))
        .route("/api/delete", post(delete_handler))
        .route("/api/mkdir", post(mkdir_handler))
        .layer(middleware::from_fn_with_state(
            Arc::clone(&state),
            auth_gate,
        ))
        .layer(middleware::from_fn_with_state(
            Arc::clone(&state),
            request_log,
        ))
        .layer(middleware::from_fn(security_headers))
        .layer(DefaultBodyLimit::disable())
        .with_state(state)
}

#[derive(Debug)]
struct ApiError {
    status: StatusCode,
    message: String,
}

impl ApiError {
    fn new(status: StatusCode, message: impl Into<String>) -> Self {
        Self {
            status,
            message: message.into(),
        }
    }

    fn bad_request(message: impl Into<String>) -> Self {
        Self::new(StatusCode::BAD_REQUEST, message)
    }

    fn forbidden(message: impl Into<String>) -> Self {
        Self::new(StatusCode::FORBIDDEN, message)
    }

    fn not_found(message: impl Into<String>) -> Self {
        Self::new(StatusCode::NOT_FOUND, message)
    }

    fn internal(message: impl Into<String>) -> Self {
        Self::new(StatusCode::INTERNAL_SERVER_ERROR, message)
    }
}

impl IntoResponse for ApiError {
    fn into_response(self) -> Response {
        (self.status, self.message).into_response()
    }
}

type ApiResult<T> = Result<T, ApiError>;

fn unix_seconds() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|duration| duration.as_secs())
        .unwrap_or(0)
}

fn io_error(context: impl AsRef<str>, error: io::Error) -> ApiError {
    ApiError::internal(format!("{}: {error}", context.as_ref()))
}

fn clean_relative_path(input: &str) -> Result<Vec<String>, ApiError> {
    if input.len() > 4096 {
        return Err(ApiError::bad_request("path is too long"));
    }
    let mut parts = Vec::new();
    for part in input.replace('\\', "/").split('/') {
        if part.is_empty() || part == "." {
            continue;
        }
        if part == ".." {
            return Err(ApiError::bad_request("parent traversal is not allowed"));
        }
        if part.chars().any(|ch| ch.is_control()) {
            return Err(ApiError::bad_request("control characters are not allowed"));
        }
        parts.push(part.to_string());
    }
    Ok(parts)
}

fn path_within(root: &Path, candidate: &Path) -> bool {
    let mut existing = candidate;
    while !existing.exists() {
        let Some(parent) = existing.parent() else {
            return false;
        };
        existing = parent;
    }
    existing
        .canonicalize()
        .map(|path| path.starts_with(root))
        .unwrap_or(false)
}

fn safe_join(root: &Path, input: &str) -> Result<PathBuf, ApiError> {
    let parts = clean_relative_path(input)?;
    let mut candidate = root.to_path_buf();
    for part in parts {
        if Path::new(&part)
            .components()
            .any(|component| !matches!(component, Component::Normal(_)))
        {
            return Err(ApiError::bad_request("invalid path component"));
        }
        candidate.push(part);
    }
    if !path_within(root, &candidate) {
        return Err(ApiError::forbidden("path escapes the shared folder"));
    }
    Ok(candidate)
}

fn display_relative(root: &Path, path: &Path) -> String {
    path.strip_prefix(root)
        .unwrap_or(path)
        .components()
        .filter_map(|component| match component {
            Component::Normal(part) => Some(part.to_string_lossy().into_owned()),
            _ => None,
        })
        .collect::<Vec<_>>()
        .join("/")
}

#[derive(Serialize)]
struct Entry {
    name: String,
    path: String,
    is_dir: bool,
    size: u64,
    modified: u64,
}

#[derive(Serialize)]
struct ListResponse {
    path: String,
    entries: Vec<Entry>,
}

#[derive(Deserialize)]
struct PathQuery {
    #[serde(default)]
    path: String,
}

#[derive(Deserialize)]
struct PathBody {
    path: String,
}

#[derive(Serialize)]
struct InfoResponse {
    name: &'static str,
    version: &'static str,
    root: String,
    readonly: bool,
    platform: &'static str,
    started_at: u64,
    stats: StatsSnapshot,
}

async fn index_handler() -> Response {
    (
        [(header::CONTENT_TYPE, "text/html; charset=utf-8")],
        INDEX_HTML,
    )
        .into_response()
}

async fn styles_handler() -> Response {
    (
        [(header::CONTENT_TYPE, "text/css; charset=utf-8")],
        STYLES_CSS,
    )
        .into_response()
}

async fn scripts_handler() -> Response {
    (
        [(
            header::CONTENT_TYPE,
            "application/javascript; charset=utf-8",
        )],
        SCRIPTS_JS,
    )
        .into_response()
}

async fn health_handler() -> &'static str {
    "ok\n"
}

async fn info_handler(State(state): State<Arc<AppState>>) -> Json<InfoResponse> {
    Json(InfoResponse {
        name: "OpenDrop",
        version: env!("CARGO_PKG_VERSION"),
        root: state.root.display().to_string(),
        readonly: state.readonly,
        platform: std::env::consts::OS,
        started_at: state.started_at,
        stats: state.stats.snapshot(),
    })
}

async fn list_handler(
    State(state): State<Arc<AppState>>,
    Query(query): Query<PathQuery>,
) -> ApiResult<Json<ListResponse>> {
    let dir = safe_join(&state.root, &query.path)?;
    let metadata = tokio::fs::metadata(&dir)
        .await
        .map_err(|_| ApiError::not_found("folder not found"))?;
    if !metadata.is_dir() {
        return Err(ApiError::bad_request("path is not a folder"));
    }
    let mut read_dir = tokio::fs::read_dir(&dir)
        .await
        .map_err(|e| io_error("read folder", e))?;
    let mut entries = Vec::new();
    while let Some(item) = read_dir
        .next_entry()
        .await
        .map_err(|e| io_error("read folder entry", e))?
    {
        let metadata = item
            .metadata()
            .await
            .map_err(|e| io_error("read file metadata", e))?;
        let modified = metadata
            .modified()
            .ok()
            .and_then(|time| time.duration_since(UNIX_EPOCH).ok())
            .map(|duration| duration.as_secs())
            .unwrap_or(0);
        entries.push(Entry {
            name: item.file_name().to_string_lossy().into_owned(),
            path: display_relative(&state.root, &item.path()),
            is_dir: metadata.is_dir(),
            size: if metadata.is_dir() { 0 } else { metadata.len() },
            modified,
        });
    }
    entries.sort_by(|a, b| {
        b.is_dir
            .cmp(&a.is_dir)
            .then_with(|| a.name.to_lowercase().cmp(&b.name.to_lowercase()))
    });
    let path = display_relative(&state.root, &dir);
    Ok(Json(ListResponse { path, entries }))
}

async fn upload_handler(
    State(state): State<Arc<AppState>>,
    Query(query): Query<PathQuery>,
    body: Body,
) -> ApiResult<Json<Entry>> {
    if state.readonly {
        return Err(ApiError::forbidden("server is read-only"));
    }
    if query.path.trim().is_empty() {
        return Err(ApiError::bad_request("missing upload path"));
    }
    let target = safe_join(&state.root, &query.path)?;
    if target.file_name().is_none() {
        return Err(ApiError::bad_request("upload path has no file name"));
    }
    if target.is_dir() {
        return Err(ApiError::bad_request("cannot overwrite a folder"));
    }
    if let Some(parent) = target.parent() {
        tokio::fs::create_dir_all(parent)
            .await
            .map_err(|e| io_error("create parent folder", e))?;
    }

    state.stats.active_uploads.fetch_add(1, Ordering::Relaxed);
    let result = write_upload(body, &target).await;
    state.stats.active_uploads.fetch_sub(1, Ordering::Relaxed);
    let bytes = result?;
    state
        .stats
        .uploaded_bytes
        .fetch_add(bytes, Ordering::Relaxed);
    state.stats.upload_count.fetch_add(1, Ordering::Relaxed);

    let metadata = tokio::fs::metadata(&target)
        .await
        .map_err(|e| io_error("read uploaded file", e))?;
    let relative = display_relative(&state.root, &target);
    if let Some(logger) = &state.logger {
        logger.info(
            "upload_complete",
            json!({ "path": relative, "bytes": bytes }),
        );
    }
    Ok(Json(Entry {
        name: target
            .file_name()
            .map(|name| name.to_string_lossy().into_owned())
            .unwrap_or_default(),
        path: relative,
        is_dir: false,
        size: metadata.len(),
        modified: unix_seconds(),
    }))
}

async fn write_upload(body: Body, target: &Path) -> ApiResult<u64> {
    let mut file = tokio::fs::File::create(target)
        .await
        .map_err(|e| io_error("create upload file", e))?;
    let mut stream = body.into_data_stream();
    let mut written = 0u64;
    while let Some(chunk) = stream.next().await {
        let chunk = chunk.map_err(|e| ApiError::internal(format!("read upload body: {e}")))?;
        file.write_all(&chunk)
            .await
            .map_err(|e| io_error("write upload", e))?;
        written = written.saturating_add(chunk.len() as u64);
    }
    file.flush()
        .await
        .map_err(|e| io_error("flush upload", e))?;
    Ok(written)
}

fn percent_encode(text: &str) -> String {
    let mut out = String::new();
    for byte in text.as_bytes() {
        if byte.is_ascii_alphanumeric() || matches!(*byte, b'-' | b'_' | b'.' | b'~') {
            out.push(*byte as char);
        } else {
            out.push_str(&format!("%{byte:02X}"));
        }
    }
    out
}

fn download_name(path: &Path) -> String {
    path.file_name()
        .map(|name| name.to_string_lossy().into_owned())
        .unwrap_or_else(|| "download".into())
}

async fn download_handler(
    State(state): State<Arc<AppState>>,
    Query(query): Query<PathQuery>,
) -> ApiResult<Response> {
    let target = safe_join(&state.root, &query.path)?;
    let metadata = tokio::fs::metadata(&target)
        .await
        .map_err(|_| ApiError::not_found("file not found"))?;
    if metadata.is_dir() {
        return Err(ApiError::bad_request(
            "folder download is not supported yet; download files individually",
        ));
    }
    let file = tokio::fs::File::open(&target)
        .await
        .map_err(|e| io_error("open download", e))?;
    state
        .stats
        .downloaded_bytes
        .fetch_add(metadata.len(), Ordering::Relaxed);
    state.stats.download_count.fetch_add(1, Ordering::Relaxed);
    if let Some(logger) = &state.logger {
        logger.info(
            "download_started",
            json!({
                "path": display_relative(&state.root, &target),
                "bytes": metadata.len(),
            }),
        );
    }
    let stream = ReaderStream::new(file);
    let body = Body::from_stream(stream);
    let name = download_name(&target);
    let fallback: String = name
        .chars()
        .map(|ch| {
            if ch.is_ascii_alphanumeric() || matches!(ch, '-' | '_' | '.') {
                ch
            } else {
                '_'
            }
        })
        .collect();
    let disposition = format!(
        "attachment; filename=\"{fallback}\"; filename*=UTF-8''{}",
        percent_encode(&name)
    );
    let mime = mime_guess::from_path(&target)
        .first_or_octet_stream()
        .to_string();
    let mut response = Response::new(body);
    *response.status_mut() = StatusCode::OK;
    let headers = response.headers_mut();
    headers.insert(
        header::CONTENT_TYPE,
        HeaderValue::from_str(&mime)
            .unwrap_or(HeaderValue::from_static("application/octet-stream")),
    );
    headers.insert(
        header::CONTENT_LENGTH,
        HeaderValue::from_str(&metadata.len().to_string())
            .map_err(|e| ApiError::internal(format!("encode content length: {e}")))?,
    );
    headers.insert(
        header::CONTENT_DISPOSITION,
        HeaderValue::from_str(&disposition)
            .map_err(|e| ApiError::internal(format!("encode filename: {e}")))?,
    );
    Ok(response)
}

async fn delete_handler(
    State(state): State<Arc<AppState>>,
    Json(body): Json<PathBody>,
) -> ApiResult<StatusCode> {
    if state.readonly {
        return Err(ApiError::forbidden("server is read-only"));
    }
    if body.path.trim().is_empty() {
        return Err(ApiError::bad_request("refusing to delete the shared root"));
    }
    let target = safe_join(&state.root, &body.path)?;
    let metadata = tokio::fs::metadata(&target)
        .await
        .map_err(|_| ApiError::not_found("path not found"))?;
    let is_dir = metadata.is_dir();
    if is_dir {
        tokio::fs::remove_dir_all(&target)
            .await
            .map_err(|e| io_error("delete folder", e))?;
    } else {
        tokio::fs::remove_file(&target)
            .await
            .map_err(|e| io_error("delete file", e))?;
    }
    if let Some(logger) = &state.logger {
        logger.info(
            "delete_complete",
            json!({
                "path": display_relative(&state.root, &target),
                "is_dir": is_dir,
            }),
        );
    }
    Ok(StatusCode::NO_CONTENT)
}

async fn mkdir_handler(
    State(state): State<Arc<AppState>>,
    Json(body): Json<PathBody>,
) -> ApiResult<StatusCode> {
    if state.readonly {
        return Err(ApiError::forbidden("server is read-only"));
    }
    if body.path.trim().is_empty() {
        return Err(ApiError::bad_request("missing folder path"));
    }
    let target = safe_join(&state.root, &body.path)?;
    tokio::fs::create_dir_all(&target)
        .await
        .map_err(|e| io_error("create folder", e))?;
    if let Some(logger) = &state.logger {
        logger.info(
            "mkdir_complete",
            json!({ "path": display_relative(&state.root, &target) }),
        );
    }
    Ok(StatusCode::CREATED)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rejects_parent_traversal() {
        let root = Path::new("/tmp/open-drop-test");
        assert!(safe_join(root, "../secret").is_err());
        assert!(safe_join(root, "a/../../secret").is_err());
        assert!(safe_join(root, "..\\secret").is_err());
    }

    #[test]
    fn treats_absolute_input_as_relative() {
        let temp = tempfile::tempdir().unwrap();
        let root = temp.path().canonicalize().unwrap();
        let path = safe_join(&root, "/photos/cat.jpg").unwrap();
        assert!(path.starts_with(&root));
    }

    #[test]
    fn generated_tokens_are_random_and_url_safe() {
        let a = generate_token();
        let b = generate_token();
        assert_ne!(a, b);
        assert_eq!(a.len(), 24);
        assert!(a.chars().all(|ch| ch.is_ascii_alphanumeric()));
    }
}
