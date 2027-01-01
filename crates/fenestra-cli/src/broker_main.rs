//! `fenestra-broker` — the per-user policy broker daemon.
//!
//! Listens on a Unix socket owned by the acting user, authenticates callers
//! by peer credentials (SO_PEERCRED), and exposes a JSON-lines protocol:
//!
//!   {"id":1,"method":"preview","params":{"plan":<Plan>}}
//!   {"id":2,"method":"request_approvals","params":{"plan":<Plan>}}
//!   {"id":3,"method":"execute","params":{"plan":<Plan>,"approvals":[null,"<nonce>"]}}
//!   {"id":4,"method":"grant","params":{"scope":"file:write","auto_r2":true}}
//!   {"id":5,"method":"revoke","params":{"scope":"file:write"}}   // or {} for all
//!   {"id":6,"method":"grants"}  {"id":7,"method":"stop"}  {"id":8,"method":"resume"}
//!   {"id":9,"method":"status"}  {"id":10,"method":"memory","params":{"op":"list"}}
//!
//! Every reply is {"id":N,"ok":bool,"result":...} or {"id":N,"ok":false,"error":"..."}.
//! The broker serves exactly one uid (its own); other uids are refused.

use fcl::{Command, Plan};
use fcl_adapters::helper::PrivilegedHelper;
use fcl_adapters::{
    app::AppAdapter,
    browser::BrowserAdapter,
    device::{DeviceAdapter, NetworkAdapter, PowerAdapter, StorageAdapter},
    file::FileAdapter,
    helper::HelperClient,
    settings::SettingsAdapter,
    system::*,
    Registry,
};
use fcl_broker::{AuditSink, Broker, FileAudit, Grant, GrantResult, GrantStore, State};
use fcl_catalogue::Risk;
use serde_json::{json, Value as Json};
use std::io::{BufRead, BufReader, Write};
use std::os::unix::net::{UnixListener, UnixStream};
use std::path::PathBuf;
use std::sync::Arc;

/// Durable grant store: one JSON file per broker instance (per user).
pub struct FileGrantStore {
    path: PathBuf,
    cache: std::sync::RwLock<Option<std::collections::HashMap<u32, Vec<Grant>>>>,
}

impl FileGrantStore {
    pub fn new(path: PathBuf) -> Self {
        Self {
            path,
            cache: std::sync::RwLock::new(None),
        }
    }
    fn load(&self) -> Result<std::collections::HashMap<u32, Vec<Grant>>, ()> {
        if let Some(c) = self.cache.read().unwrap().as_ref() {
            return Ok(c.clone());
        }
        let m = if self.path.exists() {
            serde_json::from_slice::<std::collections::HashMap<u32, Vec<Grant>>>(
                &std::fs::read(&self.path).map_err(|_| ())?,
            )
            .map_err(|_| ())?
        } else {
            Default::default()
        };
        *self.cache.write().unwrap() = Some(m.clone());
        Ok(m)
    }
}
impl GrantStore for FileGrantStore {
    fn grants_of(&self, uid: u32) -> GrantResult {
        Ok(self.load()?.get(&uid).cloned().unwrap_or_default())
    }
    fn put(&self, uid: u32, grants: Vec<Grant>) -> Result<(), ()> {
        let mut m = self.load()?;
        m.insert(uid, grants);
        let tmp = self.path.with_extension("json.tmp");
        std::fs::write(&tmp, serde_json::to_vec_pretty(&m).map_err(|_| ())?).map_err(|_| ())?;
        std::fs::rename(&tmp, &self.path).map_err(|_| ())?;
        *self.cache.write().unwrap() = Some(m);
        Ok(())
    }
}

/// Parse the simple `scope = { auto_r2 = true }` default-grants file.
fn parse_grants_conf(text: &str) -> Vec<Grant> {
    let mut out = Vec::new();
    for line in text.lines() {
        let l = line.trim();
        if l.is_empty() || l.starts_with('#') || l.starts_with('[') {
            continue;
        }
        if let Some((scope, rest)) = l.split_once('=') {
            out.push(Grant {
                scope: scope.trim().to_string(),
                expires_in: None,
                auto_approve_r2: rest.contains("auto_r2") && rest.contains("true"),
                issued_at: 0,
                profile: None,
            });
        }
    }
    out
}

pub struct Engine {
    pub broker: Broker<FileGrantStore, FileAudit>,
    pub registry: Registry,
    pub uid: u32,
    pub home: PathBuf,
    pub helper: Arc<HelperClient>,
}

#[derive(Debug, Clone, serde::Serialize)]
pub struct CommandResult {
    pub index: usize,
    pub fcl: String,
    pub state: String,
    pub risk: String,
    pub summary: Option<String>,
    pub data: Option<Json>,
    pub refs: std::collections::BTreeMap<String, Json>,
    pub error: Option<String>,
    pub recovery: Option<String>,
}

fn state_name(s: State) -> &'static str {
    match s {
        State::Proposed => "proposed",
        State::AwaitingApproval => "awaiting_approval",
        State::Running => "running",
        State::Completed => "completed",
        State::Denied => "denied",
        State::Cancelled => "cancelled",
        State::Failed => "failed",
    }
}

impl Engine {
    pub fn new(uid: u32, home: PathBuf, state_dir: PathBuf, audit_path: PathBuf) -> Self {
        let broker = Broker::new(
            FileGrantStore::new(state_dir.join("grants.json")),
            FileAudit::new(audit_path),
        );
        let mut registry = Registry::new();
        registry.register(Arc::new(FileAdapter));
        registry.register(Arc::new(AppAdapter::new()));
        registry.register(Arc::new(SystemAdapter));
        registry.register(Arc::new(ProcessAdapter));
        registry.register(Arc::new(ServiceAdapter));
        registry.register(Arc::new(UserAdapter));
        registry.register(Arc::new(SessionAdapter));
        registry.register(Arc::new(DiagnosticsAdapter));
        registry.register(Arc::new(UpdateAdapter));
        registry.register(Arc::new(RecoveryAdapter));
        registry.register(Arc::new(DeviceAdapter));
        registry.register(Arc::new(NetworkAdapter));
        registry.register(Arc::new(StorageAdapter));
        registry.register(Arc::new(PowerAdapter));
        registry.register(Arc::new(SettingsAdapter::new()));
        registry.register(Arc::new(BrowserAdapter::unavailable()));
        Self {
            broker,
            registry,
            uid,
            home,
            helper: Arc::new(HelperClient::new()),
        }
    }

    pub fn now(&self) -> u64 {
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_secs())
            .unwrap_or(0)
    }

    /// Initialise the user's grants from /etc/fenestra/grants.conf on first run.
    pub fn seed_default_grants(&self, conf_path: &str) -> usize {
        if !self
            .broker
            .grants
            .grants_of(self.uid)
            .map(|g| g.is_empty())
            .unwrap_or(false)
        {
            return 0;
        }
        let Ok(text) = std::fs::read_to_string(conf_path) else {
            return 0;
        };
        let mut n = 0;
        for mut g in parse_grants_conf(&text) {
            g.issued_at = self.now();
            if self.broker.grant(self.uid, g, self.now()).is_ok() {
                n += 1;
            }
        }
        n
    }

    fn ctx(&self, scope: &str) -> fcl_adapters::ExecCtx {
        fcl_adapters::ExecCtx {
            uid: self.uid,
            home: self.home.clone(),
            scope: scope.to_string(),
            handles: Arc::new(fcl_broker::Handles::new()),
            now: self.now(),
            deadline: fcl_broker::Deadline::after(std::time::Duration::from_secs(60)),
            helper: Some(self.helper.clone()),
            resolved: Default::default(),
            approval_nonce: None,
        }
    }

    /// Execute an authorized plan. Stops at the first failure (remaining
    /// commands are reported as cancelled) unless `continue_on_error` is set.
    pub async fn execute(
        &self,
        plan: &Plan,
        approvals: &[Option<String>],
        continue_on_error: bool,
    ) -> Vec<CommandResult> {
        let mut results = Vec::new();
        let handles = Arc::new(fcl_broker::Handles::new());
        let mut profile = "default".to_string();
        let mut aborted: Option<String> = None;
        for (i, cmd) in plan.commands.iter().enumerate() {
            let fcl_text = cmd.to_fcl();
            if let Some(reason) = &aborted {
                results.push(CommandResult {
                    index: i,
                    fcl: fcl_text,
                    state: "cancelled".into(),
                    risk: cmd.risk.label().into(),
                    summary: None,
                    data: None,
                    refs: Default::default(),
                    error: Some(reason.clone()),
                    recovery: None,
                });
                self.audit(cmd, None, State::Cancelled, Some(reason));
                continue;
            }
            let approval = approvals.get(i).and_then(|a| a.clone());
            match self
                .broker
                .authorize(cmd, self.uid, approval.as_deref(), self.now())
            {
                Err(reason) => {
                    let msg = format!("{}: {}", cmd.id, reason.message());
                    self.audit(cmd, None, State::Denied, Some(&msg));
                    results.push(CommandResult { index: i, fcl: fcl_text, state: "denied".into(), risk: cmd.risk.label().into(), summary: None, data: None, refs: Default::default(), error: Some(msg.clone()), recovery: Some("Approve the exact action (fcl run --yes, or the approval dialog) and run again; check Settings > AI > Permissions for grants.".into()) });
                    aborted = Some(format!("plan stopped: {}", msg));
                }
                Ok(_) => {
                    let scope = if cmd.domain == fcl_catalogue::Domain::Browser {
                        format!("browser:{}", profile)
                    } else {
                        format!("user:{}", self.uid)
                    };
                    let mut ctx = self.ctx(&scope);
                    ctx.handles = handles.clone();
                    ctx.approval_nonce = approval.clone();
                    match self.registry.dispatch(cmd, &ctx).await {
                        Ok(out) => {
                            let mut refs = std::collections::BTreeMap::new();
                            for (name, kind, value) in &out.refs {
                                handles.mint(
                                    name,
                                    *kind,
                                    &scope,
                                    self.uid,
                                    value.clone(),
                                    self.now(),
                                    fcl_broker::HANDLE_TTL,
                                );
                                refs.insert(name.clone(), json!({"kind": serde_json::to_value(kind).unwrap(), "expires_in": fcl_broker::HANDLE_TTL.as_secs()}));
                            }
                            if cmd.id == "browser.select" {
                                if let Some(p) = cmd.arg("profile").and_then(|v| v.as_str()) {
                                    profile = p.to_string();
                                }
                            }
                            self.audit(
                                cmd,
                                approval.as_deref(),
                                State::Completed,
                                Some(&out.summary),
                            );
                            results.push(CommandResult {
                                index: i,
                                fcl: fcl_text,
                                state: "completed".into(),
                                risk: cmd.risk.label().into(),
                                summary: Some(out.summary),
                                data: Some(out.data),
                                refs,
                                error: None,
                                recovery: None,
                            });
                        }
                        Err(e) => {
                            let (state, recovery) = match &e {
                                fcl_adapters::AdapterError::Unsupported { .. } => (State::Failed, Some("This function is not available on this system. See docs/Compatibility/feature-coverage-matrix.md for the supported hardware/software conditions.".into())),
                                fcl_adapters::AdapterError::Denied { .. } => (State::Denied, None),
                                fcl_adapters::AdapterError::Failed { recovery, .. } => (State::Failed, recovery.clone()),
                            };
                            self.audit(cmd, approval.as_deref(), state, Some(&e.to_string()));
                            let msg = e.to_string();
                            results.push(CommandResult {
                                index: i,
                                fcl: fcl_text,
                                state: state_name(state).into(),
                                risk: cmd.risk.label().into(),
                                summary: None,
                                data: None,
                                refs: Default::default(),
                                error: Some(msg.clone()),
                                recovery,
                            });
                            if !continue_on_error {
                                aborted = Some(format!("plan stopped: {}", msg));
                            }
                        }
                    }
                }
            }
        }
        results
    }

    fn audit(&self, cmd: &Command, approval: Option<&str>, state: State, detail: Option<&str>) {
        self.broker.audit.append(&self.broker.audit_record(
            cmd,
            self.uid,
            approval,
            state,
            detail.map(str::to_string),
            self.now(),
        ));
    }
}

fn peer_uid(stream: &UnixStream) -> std::io::Result<u32> {
    let mut creds: libc::ucred = unsafe { std::mem::zeroed() };
    let mut len = std::mem::size_of::<libc::ucred>() as libc::socklen_t;
    let r = unsafe {
        libc::getsockopt(
            stream.as_raw_fd(),
            libc::SOL_SOCKET,
            libc::SO_PEERCRED,
            &mut creds as *mut _ as *mut libc::c_void,
            &mut len,
        )
    };
    if r != 0 {
        return Err(std::io::Error::last_os_error());
    }
    Ok(creds.uid)
}
use std::os::unix::io::AsRawFd;

static RT: std::sync::OnceLock<tokio::runtime::Runtime> = std::sync::OnceLock::new();
fn rt() -> &'static tokio::runtime::Runtime {
    RT.get_or_init(|| {
        tokio::runtime::Builder::new_multi_thread()
            .worker_threads(2)
            .enable_all()
            .build()
            .expect("tokio runtime")
    })
}

fn handle(engine: &Engine, req: &Json) -> Result<Json, String> {
    let method = req["method"].as_str().unwrap_or("");
    let p = &req["params"];
    let now = engine.now();
    let plan_of = |v: &Json| -> Result<Plan, String> {
        serde_json::from_value::<Plan>(v.clone()).map_err(|e| format!("invalid plan: {}", e))
    };
    match method {
        "ping" => Ok(json!({"pong": true, "broker": "fenestra", "uid": engine.uid})),
        "status" => Ok(json!({
            "stopped": engine.broker.stop.is_stopped(),
            "pending_approvals": engine.broker.approvals.len(),
            "catalogue_version": fcl_catalogue::Catalogue::version(),
            "helper_available": engine.helper.available(),
            "adapters": ["file", "app", "system", "process", "service", "user", "session", "diagnostics", "update", "recovery", "device", "network", "storage", "power", "settings", "browser"],
        })),
        "preview" => {
            let plan = plan_of(&p["plan"])?;
            Ok(
                serde_json::to_value(engine.broker.preview(&plan, engine.uid, now))
                    .map_err(|e| e.to_string())?,
            )
        }
        "request_approvals" => {
            let plan = plan_of(&p["plan"])?;
            Ok(
                json!({"nonces": engine.broker.request_approvals(&plan, engine.uid, now), "ttl_seconds": engine.broker.approval_ttl.as_secs()}),
            )
        }
        "execute" => {
            let plan = plan_of(&p["plan"])?;
            let approvals: Vec<Option<String>> =
                serde_json::from_value(p["approvals"].clone()).unwrap_or_default();
            let results = rt().block_on(engine.execute(
                &plan,
                &approvals,
                p["continue_on_error"].as_bool().unwrap_or(false),
            ));
            let all_ok = results.iter().all(|r| r.state == "completed");
            Ok(json!({"results": results, "all_completed": all_ok}))
        }
        "grants" => Ok(
            json!({"grants": engine.broker.grants.grants_of(engine.uid).map_err(|_| "policy state unavailable".to_string())?, "stopped": engine.broker.stop.is_stopped()}),
        ),
        "grant" => {
            let scope = p["scope"].as_str().ok_or("scope required")?;
            if scope.is_empty() || !scope.contains(':') || scope.len() > 64 {
                return Err("invalid scope".into());
            }
            let g = Grant {
                scope: scope.to_string(),
                expires_in: p["expires_in"].as_u64(),
                auto_approve_r2: p["auto_r2"].as_bool().unwrap_or(false),
                issued_at: 0,
                profile: None,
            };
            engine
                .broker
                .grant(engine.uid, g, now)
                .map_err(|_| "policy state unavailable".to_string())?;
            Ok(json!({"granted": scope}))
        }
        "revoke" => engine
            .broker
            .revoke(engine.uid, p["scope"].as_str())
            .map(|n| json!({"revoked": n}))
            .map_err(|_| "policy state unavailable".to_string()),
        "stop" => {
            engine.broker.stop.stop();
            Ok(json!({"stopped": true}))
        }
        "resume" => {
            engine.broker.stop.resume();
            Ok(json!({"stopped": false}))
        }
        "memory" => {
            let dir = engine.home.join(".local/share/fenestra/memory");
            let mem = fcl_ai::Memory::open(&dir).map_err(|e| format!("{:?}", e))?;
            match p["op"].as_str().unwrap_or("") {
                "list" => Ok(json!({"entries": mem.list_all(), "scopes": mem.scopes()})),
                "remember" => {
                    let kind = match p["kind"].as_str().unwrap_or("fact") {
                        "summary" => fcl_ai::MemoryKind::SessionSummary,
                        "suggestion" => fcl_ai::MemoryKind::Suggestion,
                        _ => fcl_ai::MemoryKind::Fact,
                    };
                    let e = mem
                        .remember(
                            p["scope"].as_str().unwrap_or("general"),
                            kind,
                            p["text"].as_str().unwrap_or(""),
                            now,
                            p["retention_days"].as_u64().unwrap_or(90) as u32,
                        )
                        .map_err(|e| format!("{:?}", e))?;
                    Ok(json!({"id": e.id}))
                }
                "edit" => mem
                    .edit(
                        p["id"].as_str().unwrap_or(""),
                        p["text"].as_str().unwrap_or(""),
                    )
                    .map(|_| json!({"edited": true}))
                    .map_err(|e| format!("{:?}", e)),
                "forget" => mem
                    .forget(p["id"].as_str().unwrap_or(""))
                    .map(|_| json!({"forgotten": true}))
                    .map_err(|e| format!("{:?}", e)),
                "forget_scope" => mem
                    .forget_scope(p["scope"].as_str().unwrap_or(""))
                    .map(|_| json!({"forgotten": true}))
                    .map_err(|e| format!("{:?}", e)),
                "forget_all" => mem
                    .forget_everything()
                    .map(|n| json!({"forgotten": n}))
                    .map_err(|e| format!("{:?}", e)),
                "export" => Ok(mem.export()),
                "purge" => Ok(json!({"purged": mem.purge_expired(now)})),
                other => Err(format!("unknown memory op '{}'", other)),
            }
        }
        other => Err(format!("unknown method '{}'", other)),
    }
}

fn main() {
    let mut args = std::env::args().skip(1);
    let mut socket = None;
    let mut state = None;
    let mut audit = None;
    let mut grants_conf = "/etc/fenestra/grants.conf".to_string();
    let mut home_override = None;
    while let Some(a) = args.next() {
        match a.as_str() {
            "--home" => home_override = args.next().map(PathBuf::from),
            "--socket" => socket = args.next().map(PathBuf::from),
            "--state" => state = args.next().map(PathBuf::from),
            "--audit" => audit = args.next().map(PathBuf::from),
            "--grants" => grants_conf = args.next().unwrap_or_default(),
            _ => {}
        }
    }
    let socket = socket.unwrap_or_else(|| PathBuf::from("/run/fenestra/broker.sock"));
    let state = state.unwrap_or_else(|| PathBuf::from("/var/lib/fenestra"));
    let audit = audit.unwrap_or_else(|| PathBuf::from("/var/log/fenestra/audit.log"));
    let uid = unsafe { libc::getuid() };
    if uid == 0 {
        eprintln!("fenestra-broker refuses to run as root: the AI control plane is unprivileged (WUN-SEC-006).");
        std::process::exit(2);
    }
    let home = home_override.unwrap_or_else(|| fcl_adapters::ExecCtx::user_home(uid));
    for d in [
        state.clone(),
        audit.parent().map(PathBuf::from).unwrap_or_default(),
        socket.parent().map(PathBuf::from).unwrap_or_default(),
    ] {
        if !d.as_os_str().is_empty() {
            let _ = std::fs::create_dir_all(&d);
        }
    }
    let engine = Arc::new(Engine::new(uid, home.clone(), state, audit));
    let seeded = engine.seed_default_grants(&grants_conf);
    let _ = std::fs::remove_file(&socket);
    let listener = match UnixListener::bind(&socket) {
        Ok(l) => l,
        Err(e) => {
            eprintln!("cannot bind {}: {}", socket.display(), e);
            std::process::exit(1);
        }
    };
    engine.broker.audit.append(&fcl_broker::AuditRecord {
        ts: engine.now(),
        actor_uid: uid,
        operation: "broker.start".into(),
        capabilities: vec![],
        target_class: "system".into(),
        risk: Risk::R0,
        approval: None,
        outcome: State::Completed,
        detail: Some(format!("seeded {} default grants", seeded)),
    });
    eprintln!(
        "fenestra-broker: serving uid {} on {} ({} default grants)",
        uid,
        socket.display(),
        seeded
    );
    for stream in listener.incoming() {
        let Ok(stream) = stream else { continue };
        let engine = engine.clone();
        std::thread::spawn(move || {
            let _ = serve(&engine, stream);
        });
    }
}

fn serve(engine: &Engine, stream: UnixStream) -> std::io::Result<()> {
    stream.set_nonblocking(false)?;
    match peer_uid(&stream) {
        Ok(uid) if uid == engine.uid => {}
        Ok(uid) => {
            eprintln!("fenestra-broker: refused connection from uid {}", uid);
            return Ok(());
        }
        Err(e) => {
            eprintln!("fenestra-broker: cannot authenticate peer: {}", e);
            return Ok(());
        }
    }
    let mut reader = BufReader::new(stream.try_clone()?);
    let mut line = String::new();
    loop {
        line.clear();
        if reader.read_line(&mut line)? == 0 {
            return Ok(());
        }
        let trimmed = line.trim();
        if trimmed.is_empty() {
            continue;
        }
        let reply = match serde_json::from_str::<Json>(trimmed) {
            Ok(req) => {
                let id = req["id"].clone();
                match handle(engine, &req) {
                    Ok(result) => json!({"id": id, "ok": true, "result": result}),
                    Err(error) => json!({"id": id, "ok": false, "error": error}),
                }
            }
            Err(e) => {
                json!({"id": Json::Null, "ok": false, "error": format!("bad request: {}", e)})
            }
        };
        let mut out = stream.try_clone()?;
        writeln!(out, "{}", reply)?;
        out.flush()?;
    }
}
