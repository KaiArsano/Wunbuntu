//! `fenestra-desktop` — the Fenestra desktop shell server.
//!
//! Serves the web desktop (static files), exposes a small JSON API that
//! proxies to the user's policy broker, and provides the *human* terminal
//! (a real pty running the user's login shell). The two language surfaces stay
//! separate: FCL commands go through `/api/*` to the broker; the terminal is
//! the ordinary Unix shell and never interprets FCL (WUN-UI-029).
//!
//! Security: the server binds to loopback by default and requires a per-boot
//! random token (injected into index.html as a <meta> tag) on every API and
//! WebSocket request. It runs unprivileged as the logged-in user.

use axum::extract::ws::{Message, WebSocket};
use axum::extract::{RawQuery, State, WebSocketUpgrade};
use axum::http::{header, HeaderMap, Request, StatusCode};
use axum::response::{Html, IntoResponse, Response};
use axum::routing::{get, post};
use axum::{Json as AxumJson, Router};
use fcl_ai::Planner;
use serde_json::{json, Value as Json};
use std::io::{BufRead, BufReader, Write};
use std::net::SocketAddr;
use std::os::unix::net::UnixStream;
use std::path::PathBuf;
use std::sync::Arc;

#[derive(Clone)]
struct AppState {
    socket: PathBuf,
    static_dir: PathBuf,
    token: Arc<String>,
    uid: u32,
}

fn broker(state: &AppState, method: &str, params: Json) -> Result<Json, String> {
    let mut stream =
        UnixStream::connect(&state.socket).map_err(|e| format!("broker unreachable: {}", e))?;
    writeln!(
        stream,
        "{}",
        json!({"id": 1, "method": method, "params": params})
    )
    .map_err(|e| e.to_string())?;
    let mut line = String::new();
    BufReader::new(stream)
        .read_line(&mut line)
        .map_err(|e| e.to_string())?;
    let reply: Json =
        serde_json::from_str(&line).map_err(|e| format!("bad broker reply: {}", e))?;
    if reply["ok"] == true {
        Ok(reply["result"].clone())
    } else {
        Err(reply["error"]
            .as_str()
            .unwrap_or("broker error")
            .to_string())
    }
}

fn authorized(state: &AppState, headers: &HeaderMap) -> bool {
    headers
        .get("x-fenestra-token")
        .and_then(|v| v.to_str().ok())
        == Some(state.token.as_str())
}

fn plan_from(text: &str) -> Result<fcl::Plan, String> {
    let errors = fcl::validate(&text.replace(';', "\n"));
    if !errors.is_empty() {
        return Err(errors
            .iter()
            .map(|e| e.to_string())
            .collect::<Vec<_>>()
            .join("\n"));
    }
    fcl::parse_program(&text.replace(';', "\n")).map_err(|e| e.to_string())
}

fn mime(path: &str) -> &'static str {
    match path.rsplit('.').next().unwrap_or("") {
        "html" => "text/html; charset=utf-8",
        "js" | "mjs" => "text/javascript; charset=utf-8",
        "css" => "text/css; charset=utf-8",
        "json" => "application/json",
        "svg" => "image/svg+xml",
        "png" => "image/png",
        "jpg" | "jpeg" => "image/jpeg",
        "webp" => "image/webp",
        "ico" => "image/x-icon",
        "woff2" => "font/woff2",
        "wasm" => "application/wasm",
        _ => "application/octet-stream",
    }
}

async fn serve_static(state: State<AppState>, req: Request<axum::body::Body>) -> Response {
    let path = req.uri().path().trim_start_matches('/');
    let path = if path.is_empty() { "index.html" } else { path };
    // No traversal: resolve inside the static dir only.
    let full = state.static_dir.join(path);
    if !full.starts_with(&state.static_dir) || path.contains("..") {
        return StatusCode::NOT_FOUND.into_response();
    }
    match tokio::fs::read(&full).await {
        Ok(bytes) => {
            let mut b = bytes;
            if path.ends_with(".html") {
                let html = String::from_utf8_lossy(&b).replace("__FENESTRA_TOKEN__", &state.token);
                b = html.into_bytes();
            }
            ([(header::CONTENT_TYPE, mime(path))], b).into_response()
        }
        Err(_) if !path.contains('.') => {
            // SPA fallback
            match tokio::fs::read(state.static_dir.join("index.html")).await {
                Ok(bytes) => {
                    let html = String::from_utf8_lossy(&bytes).replace("__FENESTRA_TOKEN__", &state.token);
                    Html(html).into_response()
                }
                Err(_) => Html(format!("<h1>Fenestra</h1><p>Desktop assets not found at {}. Run the web desktop build (desktop/) first.</p>", state.static_dir.display())).into_response(),
            }
        }
        Err(_) => StatusCode::NOT_FOUND.into_response(),
    }
}

async fn api_plan(
    State(s): State<AppState>,
    headers: HeaderMap,
    AxumJson(body): AxumJson<Json>,
) -> Response {
    if !authorized(&s, &headers) {
        return StatusCode::FORBIDDEN.into_response();
    }
    let goal = body["goal"].as_str().unwrap_or("");
    let mem = fcl_ai::Memory::open(
        std::env::var("HOME")
            .map(|h| PathBuf::from(h).join(".local/share/fenestra/memory"))
            .unwrap_or_default(),
    )
    .ok();
    let ctx = fcl_ai::PlanContext {
        preferred_browser: mem
            .as_ref()
            .and_then(|m| m.lookup("preferences", "preferred browser")),
        home_display: "~".into(),
    };
    let result = fcl_ai::RulePlanner.plan(goal, &ctx);
    let mut out = serde_json::to_value(&result).unwrap_or_default();
    if let Some(plan) = &result.plan {
        match broker(&s, "preview", json!({"plan": plan})) {
            Ok(p) => out["preview"] = p,
            Err(e) => out["preview_error"] = json!(e),
        }
    }
    AxumJson(out).into_response()
}

async fn api_fcl(
    State(s): State<AppState>,
    headers: HeaderMap,
    AxumJson(body): AxumJson<Json>,
) -> Response {
    if !authorized(&s, &headers) {
        return StatusCode::FORBIDDEN.into_response();
    }
    match plan_from(body["fcl"].as_str().unwrap_or("")) {
        Err(e) => AxumJson(json!({"ok": false, "errors": e})).into_response(),
        Ok(plan) => match broker(&s, "preview", json!({"plan": plan})) {
            Ok(p) => {
                AxumJson(json!({"ok": true, "fcl": plan.to_fcl(), "preview": p})).into_response()
            }
            Err(e) => AxumJson(json!({"ok": false, "errors": e})).into_response(),
        },
    }
}

/// Execute an FCL text. Consequential commands require `approve: true`, which
/// requests fresh nonces for exactly the commands previewed and executes.
async fn api_execute(
    State(s): State<AppState>,
    headers: HeaderMap,
    AxumJson(body): AxumJson<Json>,
) -> Response {
    if !authorized(&s, &headers) {
        return StatusCode::FORBIDDEN.into_response();
    }
    let plan = match plan_from(body["fcl"].as_str().unwrap_or("")) {
        Ok(p) => p,
        Err(e) => return AxumJson(json!({"ok": false, "errors": e})).into_response(),
    };
    let preview = match broker(&s, "preview", json!({"plan": plan})) {
        Ok(p) => p,
        Err(e) => return AxumJson(json!({"ok": false, "errors": e})).into_response(),
    };
    let needs = preview["requires_approval"].as_u64().unwrap_or(0);
    if needs > 0 && body["approve"].as_bool() != Some(true) {
        return AxumJson(
            json!({"ok": false, "needs_approval": needs, "preview": preview, "fcl": plan.to_fcl()}),
        )
        .into_response();
    }
    let approvals = match broker(&s, "request_approvals", json!({"plan": plan})) {
        Ok(a) => a["nonces"].clone(),
        Err(e) => return AxumJson(json!({"ok": false, "errors": e})).into_response(),
    };
    match broker(
        &s,
        "execute",
        json!({"plan": plan, "approvals": approvals, "continue_on_error": body["continue_on_error"].as_bool().unwrap_or(false)}),
    ) {
        Ok(r) => {
            AxumJson(json!({"ok": true, "fcl": plan.to_fcl(), "preview": preview, "execution": r}))
                .into_response()
        }
        Err(e) => AxumJson(json!({"ok": false, "errors": e})).into_response(),
    }
}

async fn api_proxy(
    State(s): State<AppState>,
    headers: HeaderMap,
    AxumJson(body): AxumJson<Json>,
) -> Response {
    if !authorized(&s, &headers) {
        return StatusCode::FORBIDDEN.into_response();
    }
    let method = body["method"].as_str().unwrap_or("");
    if !matches!(
        method,
        "status" | "grants" | "grant" | "revoke" | "stop" | "resume" | "memory"
    ) {
        return AxumJson(
            json!({"ok": false, "errors": "method not allowed through the desktop bridge"}),
        )
        .into_response();
    }
    match broker(&s, method, body["params"].clone()) {
        Ok(r) => AxumJson(json!({"ok": true, "result": r})).into_response(),
        Err(e) => AxumJson(json!({"ok": false, "errors": e})).into_response(),
    }
}

async fn api_catalogue(State(s): State<AppState>, headers: HeaderMap) -> Response {
    if !authorized(&s, &headers) {
        return StatusCode::FORBIDDEN.into_response();
    }
    let cmds: Vec<Json> = fcl_catalogue::Catalogue::all().iter().map(|c| json!({
        "id": c.id, "domain": c.domain.as_str(), "verb": c.verb, "risk": c.risk, "risk_label": c.risk.label(),
        "scopes": c.scopes, "effects": c.effects.iter().map(|e| e.label()).collect::<Vec<_>>(), "summary": c.summary,
        "args": c.args.iter().map(|a| json!({"name": a.name, "type": a.ty.type_label(), "optional": a.optional})).collect::<Vec<_>>(),
    })).collect();
    AxumJson(json!({"version": fcl_catalogue::Catalogue::version(), "commands": cmds}))
        .into_response()
}

async fn ws_shell(
    State(s): State<AppState>,
    headers: HeaderMap,
    RawQuery(query): RawQuery,
    ws: WebSocketUpgrade,
) -> Response {
    // Browsers cannot set custom headers on WebSocket; accept the token as a query param too.
    let q_token = query
        .as_deref()
        .and_then(|q| q.split('&').find_map(|kv| kv.strip_prefix("token=")))
        .map(urldecode);
    if !authorized(&s, &headers) && q_token.as_deref() != Some(s.token.as_str()) {
        return StatusCode::FORBIDDEN.into_response();
    }
    ws.on_upgrade(move |socket| async move { shell_session(socket).await })
}

/// Human terminal: a login shell on a pty, bridged to the browser.
async fn shell_session(mut socket: WebSocket) {
    let _ = shell_session_inner(&mut socket).await;
}

async fn shell_session_inner(socket: &mut WebSocket) -> Result<(), String> {
    let pty = portable_pty::native_pty_system()
        .openpty(portable_pty::PtySize {
            rows: 24,
            cols: 100,
            pixel_width: 0,
            pixel_height: 0,
        })
        .map_err(|e| e.to_string())?;
    let shell = std::env::var("SHELL").unwrap_or_else(|_| "/bin/bash".into());
    let mut cmd = portable_pty::CommandBuilder::new(&shell);
    cmd.arg("-l");
    cmd.env("TERM", "xterm-256color");
    cmd.env("HOME", std::env::var("HOME").unwrap_or_default());
    cmd.cwd(std::env::var("HOME").unwrap_or_else(|_| "/".into()));
    let mut child = pty.slave.spawn_command(cmd).map_err(|e| e.to_string())?;
    drop(pty.slave);
    let mut reader = pty.master.try_clone_reader().map_err(|e| e.to_string())?;
    let writer = pty.master.take_writer().map_err(|e| e.to_string())?;
    let (tx, mut rx) = tokio::sync::mpsc::channel::<Vec<u8>>(64);
    std::thread::spawn(move || {
        use std::io::Read;
        let mut buf = vec![0u8; 4096];
        loop {
            match reader.read(&mut buf) {
                Ok(0) | Err(_) => break,
                Ok(n) => {
                    if tx.blocking_send(buf[..n].to_vec()).is_err() {
                        break;
                    }
                }
            }
        }
    });
    let writer = Arc::new(tokio::sync::Mutex::new(writer));
    let writer2 = writer.clone();
    loop {
        tokio::select! {
            data = rx.recv() => {
                match data {
                    Some(bytes) => { if socket.send(Message::Binary(bytes.into())).await.is_err() { break; } }
                    None => { let _ = socket.send(Message::Text("\u{1b}[0m\r\n[process exited]\r\n".to_string().into())).await; break; }
                }
            }
            msg = socket.recv() => {
                match msg {
                    Some(Ok(Message::Text(t))) => {
                        // Control frames: {"resize":[cols,rows]}
                        if let Ok(v) = serde_json::from_str::<Json>(&t) {
                            if let Some(r) = v["resize"].as_array() {
                                let _ = pty.master.resize(portable_pty::PtySize { cols: r[0].as_u64().unwrap_or(80) as u16, rows: r[1].as_u64().unwrap_or(24) as u16, pixel_width: 0, pixel_height: 0 });
                                continue;
                            }
                        }
                        let mut w = writer2.lock().await;
                        let _ = w.write_all(t.as_bytes());
                        let _ = w.flush();
                    }
                    Some(Ok(Message::Binary(b))) => { let mut w = writer2.lock().await; let _ = w.write_all(&b); let _ = w.flush(); }
                    Some(Ok(Message::Close(_))) | None | Some(Err(_)) => { let _ = child.kill(); break; }
                    _ => {}
                }
            }
        }
    }
    let _ = child.kill();
    Ok(())
}

fn urldecode(s: &str) -> String {
    let b = s.as_bytes();
    let mut out = Vec::new();
    let mut i = 0;
    while i < b.len() {
        match b[i] {
            b'%' if i + 2 < b.len() => {
                if let Ok(v) =
                    u8::from_str_radix(std::str::from_utf8(&b[i + 1..i + 3]).unwrap_or("zz"), 16)
                {
                    out.push(v);
                    i += 3;
                    continue;
                }
                out.push(b[i]);
                i += 1;
            }
            b'+' => {
                out.push(b' ');
                i += 1;
            }
            c => {
                out.push(c);
                i += 1;
            }
        }
    }
    String::from_utf8_lossy(&out).to_string()
}

async fn health() -> impl IntoResponse {
    AxumJson(
        json!({"product": "fenestra", "component": "desktop-shell", "version": env!("CARGO_PKG_VERSION")}),
    )
}

#[tokio::main]
async fn main() {
    let mut args = std::env::args().skip(1);
    let mut socket = PathBuf::from(format!("/run/fenestra/{}/broker.sock", unsafe {
        libc::getuid()
    }));
    let mut static_dir = PathBuf::from("/usr/share/fenestra/desktop");
    let mut listen: SocketAddr = "127.0.0.1:8080".parse().unwrap();
    while let Some(a) = args.next() {
        match a.as_str() {
            "--socket" => socket = args.next().map(PathBuf::from).unwrap_or(socket),
            "--static" => static_dir = args.next().map(PathBuf::from).unwrap_or(static_dir),
            "--port" => {
                if let Some(p) = args.next().and_then(|p| p.parse::<u16>().ok()) {
                    listen = SocketAddr::new(listen.ip(), p);
                }
            }
            "--listen" => listen = args.next().and_then(|l| l.parse().ok()).unwrap_or(listen),
            _ => {}
        }
    }
    let uid = unsafe { libc::getuid() };
    if uid == 0 {
        eprintln!("fenestra-desktop refuses to run as root.");
        std::process::exit(2);
    }
    let token = uuid::Uuid::new_v4().to_string();
    let token_file = socket.parent().map(|p| p.join("desktop-token"));
    if let Some(f) = &token_file {
        let _ = std::fs::write(f, &token);
        let _ = std::fs::set_permissions(f, std::os::unix::fs::PermissionsExt::from_mode(0o600));
    }
    let state = AppState {
        socket,
        static_dir,
        token: Arc::new(token),
        uid,
    };
    let app = Router::new()
        .route("/", get(serve_static))
        .route("/api/health", get(health))
        .route("/api/plan", post(api_plan))
        .route("/api/fcl", post(api_fcl))
        .route("/api/execute", post(api_execute))
        .route("/api/catalogue", get(api_catalogue))
        .route("/api/proxy", post(api_proxy))
        .route("/ws/shell", get(ws_shell))
        .fallback(serve_static)
        .with_state(state);
    eprintln!("fenestra-desktop: serving uid {} on http://{}", uid, listen);
    let listener = tokio::net::TcpListener::bind(listen).await.expect("bind");
    let _ = state.uid;
    axum::serve(listener, app).await.expect("serve");
}
