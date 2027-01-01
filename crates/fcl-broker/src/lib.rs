//! Fenestra policy broker.
//!
//! The broker is the trusted component that decides whether a typed FCL
//! command may run. It never depends on model output: it receives canonical
//! [`fcl::Command`] values, evaluates the acting user's grants, the command's
//! risk tier and — for consequential operations — a fresh, exact-action
//! approval bound to the command digest, user, scope, expiry and a one-time
//! nonce (WUN-AI-013/014/015). It fails closed when its policy state is
//! unavailable (WUN-AI-026), honours a visible stop control (WUN-AI-022) and
//! writes privacy-minimising audit records (WUN-AI-023).
//!
//! The approval state machine here mirrors `formal/ApprovalStateMachine.dfy`.

use fcl::{Command, Plan};
use fcl_catalogue::{Effect, RefKind, Risk};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::collections::HashMap;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, RwLock};
use std::time::{Duration, Instant};

pub const APPROVAL_TTL: Duration = Duration::from_secs(120);
pub const HANDLE_TTL: Duration = Duration::from_secs(300);

// ---------------------------------------------------------------------------
// States and decisions
// ---------------------------------------------------------------------------

/// Command lifecycle states (WUN-AI-021).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum State {
    Proposed,
    AwaitingApproval,
    Running,
    Completed,
    Denied,
    Cancelled,
    Failed,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum DenialReason {
    /// The user holds no grant covering one of the command's scopes.
    MissingScope(String),
    /// Approval store/policy state could not be read: fail closed.
    PolicyUnavailable,
    /// Stop control is active.
    Stopped,
    /// No approval was supplied for a consequential command.
    ApprovalRequired,
    UnknownApproval,
    ApprovalExpired,
    /// Approval was already consumed once.
    ApprovalReplayed,
    /// Approval digest does not match this exact command/args/scope.
    ApprovalMismatch,
    ApprovalWrongUser,
    ApprovalRevoked,
    /// A `@ref` argument is unknown, expired or from another scope.
    BadReference(String),
}

impl DenialReason {
    pub fn message(&self) -> String {
        match self {
            DenialReason::MissingScope(s) => format!("no active grant for capability '{}'", s),
            DenialReason::PolicyUnavailable => "policy state unavailable; failing closed".into(),
            DenialReason::Stopped => "AI control is stopped".into(),
            DenialReason::ApprovalRequired => "this operation needs fresh approval".into(),
            DenialReason::UnknownApproval => "unknown approval".into(),
            DenialReason::ApprovalExpired => "approval expired; approve again".into(),
            DenialReason::ApprovalReplayed => {
                "approval already used; approvals are single-use".into()
            }
            DenialReason::ApprovalMismatch => {
                "approval does not match this exact command, arguments and scope".into()
            }
            DenialReason::ApprovalWrongUser => "approval belongs to another user".into(),
            DenialReason::ApprovalRevoked => "the grant backing this approval was revoked".into(),
            DenialReason::BadReference(r) => {
                format!("reference @{} is unknown, expired or out of scope", r)
            }
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "decision", rename_all = "snake_case")]
pub enum Decision {
    Allowed,
    /// Granted, but consequential: requires a fresh approval before execution.
    NeedsApproval {
        os_authorization: bool,
    },
    Denied {
        reason: DenialReason,
    },
}

// ---------------------------------------------------------------------------
// Grants
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Grant {
    pub scope: String,
    /// None = until revoked; Some = expires this many seconds after `issued_at`.
    pub expires_in: Option<u64>,
    /// Whether R2 operations under this scope may run under the bounded
    /// user-configured grant (WUN-AI-014). Never applies to R3.
    pub auto_approve_r2: bool,
    pub issued_at: u64,
    pub profile: Option<String>,
}

#[derive(Debug, Default, Serialize, Deserialize)]
pub struct GrantFile {
    pub users: HashMap<u32, Vec<Grant>>,
}

/// Result of a grant lookup; `Err` means policy state is unavailable.
pub type GrantResult = Result<Vec<Grant>, ()>;

/// Storage for grants. Implementations must be durable in production; tests
/// use the in-memory [`MemGrantStore`].
#[allow(clippy::result_unit_err)] // the only failure is "policy state unavailable"; callers fail closed
pub trait GrantStore: Send + Sync {
    fn grants_of(&self, uid: u32) -> GrantResult;
    fn put(&self, uid: u32, grants: Vec<Grant>) -> Result<(), ()>;
}

#[derive(Default)]
pub struct MemGrantStore {
    inner: RwLock<HashMap<u32, Vec<Grant>>>,
    /// When set, every lookup fails to exercise fail-closed behaviour.
    pub fail: AtomicBool,
}

impl MemGrantStore {
    pub fn new() -> Self {
        Self::default()
    }
}
#[allow(clippy::result_unit_err)]
impl GrantStore for MemGrantStore {
    fn grants_of(&self, uid: u32) -> GrantResult {
        if self.fail.load(Ordering::SeqCst) {
            return Err(());
        }
        Ok(self
            .inner
            .read()
            .map_err(|_| ())?
            .get(&uid)
            .cloned()
            .unwrap_or_default())
    }
    fn put(&self, uid: u32, grants: Vec<Grant>) -> Result<(), ()> {
        self.inner.write().map_err(|_| ())?.insert(uid, grants);
        Ok(())
    }
}

fn active<'a>(grants: &'a [Grant], scope: &str, now: u64) -> Option<&'a Grant> {
    grants.iter().find(|g| {
        g.scope == scope
            && g.expires_in
                .is_none_or(|e| now < g.issued_at.saturating_add(e))
    })
}

// ---------------------------------------------------------------------------
// Approvals
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ApprovalRecord {
    pub nonce: String,
    pub uid: u32,
    /// SHA-256 over user, canonical command JSON, scopes, risk, catalogue version.
    pub digest: String,
    pub scopes: Vec<String>,
    pub risk: Risk,
    pub issued_at: u64,
    pub expires_at: u64,
    pub used: bool,
    pub revoked: bool,
}

#[derive(Debug, Default)]
pub struct Approvals {
    map: Mutex<HashMap<String, ApprovalRecord>>,
}

impl Approvals {
    pub fn new() -> Self {
        Self::default()
    }
    pub fn issue(&self, cmd: &Command, uid: u32, now: u64, ttl: Duration) -> String {
        let nonce = uuid::Uuid::new_v4().to_string();
        let rec = ApprovalRecord {
            nonce: nonce.clone(),
            uid,
            digest: approval_digest(cmd, uid),
            scopes: cmd.scopes.clone(),
            risk: cmd.risk,
            issued_at: now,
            expires_at: now + ttl.as_secs(),
            used: false,
            revoked: false,
        };
        self.map.lock().unwrap().insert(nonce.clone(), rec);
        nonce
    }
    /// Consume an approval exactly once for exactly this command and user.
    pub fn consume(
        &self,
        nonce: &str,
        cmd: &Command,
        uid: u32,
        now: u64,
    ) -> Result<(), DenialReason> {
        let mut map = self.map.lock().unwrap();
        let Some(rec) = map.get_mut(nonce) else {
            return Err(DenialReason::UnknownApproval);
        };
        if rec.revoked {
            return Err(DenialReason::ApprovalRevoked);
        }
        if rec.uid != uid {
            return Err(DenialReason::ApprovalWrongUser);
        }
        if rec.digest != approval_digest(cmd, uid) {
            return Err(DenialReason::ApprovalMismatch);
        }
        if now >= rec.expires_at {
            return Err(DenialReason::ApprovalExpired);
        }
        if rec.used {
            return Err(DenialReason::ApprovalReplayed);
        }
        rec.used = true;
        Ok(())
    }
    /// Invalidate approvals that depend on a revoked scope.
    pub fn revoke_scope(&self, uid: u32, scope: Option<&str>) -> usize {
        let mut n = 0;
        for rec in self.map.lock().unwrap().values_mut() {
            if rec.uid == uid && scope.is_none_or(|s| rec.scopes.iter().any(|x| x == s)) {
                rec.revoked = true;
                n += 1;
            }
        }
        n
    }
    pub fn len(&self) -> usize {
        self.map.lock().unwrap().len()
    }
    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }
}

pub fn approval_digest(cmd: &Command, uid: u32) -> String {
    let mut h = Sha256::new();
    h.update(uid.to_le_bytes());
    h.update(cmd.canonical_json());
    h.update(cmd.risk.label());
    h.update(cmd.version.to_le_bytes());
    hex(&h.finalize())
}

fn hex(b: &[u8]) -> String {
    b.iter().map(|x| format!("{:02x}", x)).collect()
}

// ---------------------------------------------------------------------------
// Short-lived typed references (handles)
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Handle {
    pub kind: RefKind,
    pub scope: String,
    pub uid: u32,
    pub expires_at: u64,
    pub value: serde_json::Value,
}

#[derive(Debug, Default)]
pub struct Handles {
    map: Mutex<HashMap<String, Handle>>,
}

impl Handles {
    pub fn new() -> Self {
        Self::default()
    }
    #[allow(clippy::too_many_arguments)] // one parameter per handle field (scope binding)
    pub fn mint(
        &self,
        name: &str,
        kind: RefKind,
        scope: &str,
        uid: u32,
        value: serde_json::Value,
        now: u64,
        ttl: Duration,
    ) {
        self.map.lock().unwrap().insert(
            name.to_string(),
            Handle {
                kind,
                scope: scope.to_string(),
                uid,
                expires_at: now + ttl.as_secs(),
                value,
            },
        );
    }
    pub fn resolve(
        &self,
        name: &str,
        kind: RefKind,
        scope: &str,
        uid: u32,
        now: u64,
    ) -> Result<serde_json::Value, DenialReason> {
        let map = self.map.lock().unwrap();
        let h = map
            .get(name)
            .ok_or_else(|| DenialReason::BadReference(name.to_string()))?;
        if h.uid != uid || h.scope != scope {
            return Err(DenialReason::BadReference(name.to_string()));
        }
        if h.kind != kind {
            return Err(DenialReason::BadReference(name.to_string()));
        }
        if now >= h.expires_at {
            return Err(DenialReason::BadReference(name.to_string()));
        }
        Ok(h.value.clone())
    }
    pub fn clear(&self, scope: Option<&str>) {
        let mut map = self.map.lock().unwrap();
        if let Some(s) = scope {
            map.retain(|_, h| h.scope != s);
        } else {
            map.clear();
        }
    }
}

// ---------------------------------------------------------------------------
// Audit
// ---------------------------------------------------------------------------

/// Privacy-minimising audit record: identifies the operation, actor,
/// capability, target class, approval and outcome — never argument values,
/// file contents, page text or credentials (WUN-AI-023, WUN-SEC-011).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AuditRecord {
    pub ts: u64,
    pub actor_uid: u32,
    pub operation: String,
    pub capabilities: Vec<String>,
    pub target_class: String,
    pub risk: Risk,
    pub approval: Option<String>,
    pub outcome: State,
    pub detail: Option<String>,
}

pub trait AuditSink: Send + Sync {
    fn append(&self, rec: &AuditRecord);
}

#[derive(Default)]
pub struct MemoryAudit {
    pub records: Mutex<Vec<AuditRecord>>,
}
impl AuditSink for MemoryAudit {
    fn append(&self, rec: &AuditRecord) {
        self.records.lock().unwrap().push(rec.clone());
    }
}

/// Writes one JSON object per line to a file.
pub struct FileAudit {
    path: std::path::PathBuf,
    lock: Mutex<()>,
}
impl FileAudit {
    pub fn new(path: impl Into<std::path::PathBuf>) -> Self {
        Self {
            path: path.into(),
            lock: Mutex::new(()),
        }
    }
}
impl AuditSink for FileAudit {
    fn append(&self, rec: &AuditRecord) {
        use std::io::Write;
        let _g = self.lock.lock().unwrap();
        if let Ok(mut f) = std::fs::OpenOptions::new()
            .create(true)
            .append(true)
            .open(&self.path)
        {
            let _ = writeln!(f, "{}", serde_json::to_string(rec).unwrap_or_default());
        }
    }
}

/// Coarse target class for audit: never the literal argument.
pub fn target_class(cmd: &Command) -> String {
    match cmd.domain {
        fcl_catalogue::Domain::File => "file".into(),
        fcl_catalogue::Domain::Browser => "web".into(),
        fcl_catalogue::Domain::App => "application".into(),
        fcl_catalogue::Domain::User => "account".into(),
        fcl_catalogue::Domain::Storage => "block-device".into(),
        fcl_catalogue::Domain::Network => "network".into(),
        _ => "system".into(),
    }
}

// ---------------------------------------------------------------------------
// Stop control
// ---------------------------------------------------------------------------

#[derive(Debug, Default, Clone)]
pub struct StopControl(Arc<AtomicBool>);

impl StopControl {
    pub fn stop(&self) {
        self.0.store(true, Ordering::SeqCst);
    }
    pub fn resume(&self) {
        self.0.store(false, Ordering::SeqCst);
    }
    pub fn is_stopped(&self) -> bool {
        self.0.load(Ordering::SeqCst)
    }
}

// ---------------------------------------------------------------------------
// Broker
// ---------------------------------------------------------------------------

pub struct Broker<G: GrantStore, A: AuditSink> {
    pub grants: G,
    pub approvals: Approvals,
    pub handles: Handles,
    pub audit: A,
    pub stop: StopControl,
    pub approval_ttl: Duration,
    pub handle_ttl: Duration,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CommandPreview {
    pub command: Command,
    pub fcl: String,
    pub decision: Decision,
    /// Human-readable data-flow labels for the preview (WUN-AI-016).
    pub data_flow: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PlanPreview {
    pub catalogue_version: u32,
    pub commands: Vec<CommandPreview>,
    pub max_risk: Risk,
    pub requires_approval: usize,
}

#[allow(clippy::result_unit_err)] // see GrantStore
impl<G: GrantStore, A: AuditSink> Broker<G, A> {
    pub fn new(grants: G, audit: A) -> Self {
        Self {
            grants,
            approvals: Approvals::new(),
            handles: Handles::new(),
            audit,
            stop: StopControl::default(),
            approval_ttl: APPROVAL_TTL,
            handle_ttl: HANDLE_TTL,
        }
    }

    /// The core policy decision, independent of model output.
    pub fn decide(&self, cmd: &Command, uid: u32, now: u64) -> Decision {
        if self.stop.is_stopped() {
            return Decision::Denied {
                reason: DenialReason::Stopped,
            };
        }
        let grants = match self.grants.grants_of(uid) {
            Ok(g) => g,
            Err(_) => {
                return Decision::Denied {
                    reason: DenialReason::PolicyUnavailable,
                }
            }
        };
        let mut r2_auto = true;
        for scope in &cmd.scopes {
            match active(&grants, scope, now) {
                Some(g) => r2_auto &= g.auto_approve_r2,
                None => {
                    return Decision::Denied {
                        reason: DenialReason::MissingScope(scope.clone()),
                    }
                }
            }
        }
        match cmd.risk {
            Risk::R0 | Risk::R1 => Decision::Allowed,
            Risk::R2 if r2_auto => Decision::Allowed,
            Risk::R2 => Decision::NeedsApproval {
                os_authorization: false,
            },
            Risk::R3 => Decision::NeedsApproval {
                os_authorization: true,
            },
        }
    }

    pub fn preview(&self, plan: &Plan, uid: u32, now: u64) -> PlanPreview {
        let commands: Vec<CommandPreview> = plan
            .commands
            .iter()
            .map(|c| CommandPreview {
                command: c.clone(),
                fcl: c.to_fcl(),
                decision: self.decide(c, uid, now),
                data_flow: c.effects.iter().map(|e| e.label().to_string()).collect(),
            })
            .collect();
        PlanPreview {
            catalogue_version: plan.catalogue_version,
            requires_approval: commands
                .iter()
                .filter(|c| matches!(&c.decision, Decision::NeedsApproval { .. }))
                .count(),
            max_risk: plan.max_risk(),
            commands,
        }
    }

    /// Create approvals for every consequential command in the plan. Returns
    /// the nonces in plan order (None for commands that need no approval).
    pub fn request_approvals(&self, plan: &Plan, uid: u32, now: u64) -> Vec<Option<String>> {
        plan.commands
            .iter()
            .map(|c| match self.decide(c, uid, now) {
                Decision::NeedsApproval { .. } => {
                    Some(self.approvals.issue(c, uid, now, self.approval_ttl))
                }
                _ => None,
            })
            .collect()
    }

    /// Authorize one command for execution: checks stop, grant, risk and — when
    /// required — consumes the supplied approval nonce.
    pub fn authorize(
        &self,
        cmd: &Command,
        uid: u32,
        approval: Option<&str>,
        now: u64,
    ) -> Result<State, DenialReason> {
        if self.stop.is_stopped() {
            return Err(DenialReason::Stopped);
        }
        match self.decide(cmd, uid, now) {
            Decision::Allowed => Ok(State::Running),
            Decision::Denied { reason } => Err(reason),
            Decision::NeedsApproval { .. } => {
                let nonce = approval.ok_or(DenialReason::ApprovalRequired)?;
                self.approvals.consume(nonce, cmd, uid, now)?;
                Ok(State::Running)
            }
        }
    }

    pub fn audit_record(
        &self,
        cmd: &Command,
        uid: u32,
        approval: Option<&str>,
        outcome: State,
        detail: Option<String>,
        now: u64,
    ) -> AuditRecord {
        AuditRecord {
            ts: now,
            actor_uid: uid,
            operation: cmd.id.clone(),
            capabilities: cmd.scopes.clone(),
            target_class: target_class(cmd),
            risk: cmd.risk,
            approval: approval.map(str::to_string),
            outcome,
            detail,
        }
    }

    /// Grant a capability scope to a user (user-controlled).
    pub fn grant(&self, uid: u32, grant: Grant, now: u64) -> Result<(), ()> {
        let mut grants = self.grants.grants_of(uid)?;
        grants.retain(|g| g.scope != grant.scope);
        let mut grant = grant;
        grant.issued_at = now;
        grants.push(grant);
        self.grants.put(uid, grants)
    }

    /// Revoke a scope (or all) for a user; invalidates dependent approvals and
    /// handles so no new or in-flight work can use them.
    pub fn revoke(&self, uid: u32, scope: Option<&str>) -> Result<usize, ()> {
        let mut grants = self.grants.grants_of(uid)?;
        let before = grants.len();
        grants.retain(|g| scope.is_some_and(|s| g.scope != s));
        self.grants.put(uid, grants)?;
        self.handles.clear(scope);
        let n = self.approvals.revoke_scope(uid, scope);
        Ok(before - self.grants.grants_of(uid)?.len() + n)
    }
}

/// Wall clock abstraction so time-dependent logic is testable.
pub trait Clock: Send + Sync {
    fn now(&self) -> u64;
}
pub struct SystemClock;
impl Clock for SystemClock {
    fn now(&self) -> u64 {
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_secs())
            .unwrap_or(0)
    }
}
pub struct MockClock(Mutex<u64>);
impl MockClock {
    pub fn new(t: u64) -> Self {
        Self(Mutex::new(t))
    }
    pub fn advance(&self, secs: u64) {
        *self.0.lock().unwrap() += secs;
    }
}
impl Clock for MockClock {
    fn now(&self) -> u64 {
        *self.0.lock().unwrap()
    }
}

/// Convenience for the data-flow preview text shown in the UI.
pub fn data_flow_text(cmd: &Command) -> String {
    let mut parts: Vec<String> = cmd.effects.iter().map(|e| e.label().to_string()).collect();
    if cmd.risk >= Risk::R2 {
        parts.push(format!("risk tier {}", cmd.risk.label()));
    }
    parts.join(", ")
}

/// Effects that move data off the device (surfaced separately by the UI).
pub fn leaves_device(cmd: &Command) -> bool {
    cmd.effects.iter().any(|e| {
        matches!(
            e,
            Effect::Upload
                | Effect::Submit
                | Effect::Send
                | Effect::Publish
                | Effect::Share
                | Effect::Download
        )
    })
}

/// Real-time deadline used to cancel long-running adapter calls.
#[derive(Debug, Clone, Default)]
pub struct Deadline(Option<Instant>);

impl Deadline {
    pub fn after(d: Duration) -> Self {
        Self(Some(Instant::now() + d))
    }
    pub fn exceeded(&self) -> bool {
        self.0.is_some_and(|t| Instant::now() >= t)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use fcl::parse_program;

    struct Ctx {
        broker: Broker<MemGrantStore, MemoryAudit>,
        clock: Arc<MockClock>,
    }
    fn ctx() -> Ctx {
        let clock = Arc::new(MockClock::new(1_000));
        let broker = Broker::new(MemGrantStore::new(), MemoryAudit::default());
        Ctx { broker, clock }
    }
    fn now(c: &Ctx) -> u64 {
        c.clock.now()
    }
    fn grant_all(c: &Ctx, uid: u32, auto_r2: bool) {
        for s in [
            "system:read",
            "file:read",
            "file:write",
            "file:delete",
            "power:control",
            "app:launch",
            "browser:read",
            "browser:interact",
            "browser:submit",
        ] {
            c.broker
                .grant(
                    uid,
                    Grant {
                        scope: s.into(),
                        expires_in: None,
                        auto_approve_r2: auto_r2,
                        issued_at: 0,
                        profile: None,
                    },
                    now(c),
                )
                .unwrap();
        }
    }
    fn cmd(src: &str) -> Command {
        parse_program(src).unwrap().commands.remove(0)
    }

    #[test]
    fn r0_runs_within_grant_and_is_denied_without_it() {
        let c = ctx();
        let status = cmd("system status");
        assert_eq!(
            c.broker.decide(&status, 7, now(&c)),
            Decision::Denied {
                reason: DenialReason::MissingScope("system:read".into())
            }
        );
        grant_all(&c, 7, false);
        assert_eq!(c.broker.decide(&status, 7, now(&c)), Decision::Allowed);
        assert_eq!(
            c.broker.decide(&status, 8, now(&c)),
            Decision::Denied {
                reason: DenialReason::MissingScope("system:read".into())
            }
        );
    }

    #[test]
    fn r2_needs_approval_unless_bounded_grant_says_otherwise() {
        let c = ctx();
        grant_all(&c, 7, false);
        let write = cmd("file write ~/a.txt \"hi\"");
        assert_eq!(
            c.broker.decide(&write, 7, now(&c)),
            Decision::NeedsApproval {
                os_authorization: false
            }
        );
        assert!(matches!(
            c.broker.authorize(&write, 7, None, now(&c)),
            Err(DenialReason::ApprovalRequired)
        ));
        grant_all(&c, 9, true);
        assert_eq!(c.broker.decide(&write, 9, now(&c)), Decision::Allowed);
    }

    #[test]
    fn r3_always_needs_approval_and_os_authorization() {
        let c = ctx();
        grant_all(&c, 7, true);
        let shutdown = cmd("power shutdown");
        assert_eq!(
            c.broker.decide(&shutdown, 7, now(&c)),
            Decision::NeedsApproval {
                os_authorization: true
            }
        );
        let del = cmd("file delete ~/a.txt");
        assert_eq!(
            c.broker.decide(&del, 7, now(&c)),
            Decision::NeedsApproval {
                os_authorization: true
            }
        );
    }

    #[test]
    fn approval_is_bound_to_exact_command_args_user_and_single_use() {
        let c = ctx();
        grant_all(&c, 7, false);
        let write = cmd("file write ~/a.txt \"hello\"");
        let nonce = c.broker.request_approvals(
            &Plan {
                commands: vec![write.clone()],
                catalogue_version: 1,
            },
            7,
            now(&c),
        )[0]
        .clone()
        .unwrap();
        // Different content -> mismatch (any material change invalidates).
        let other = cmd("file write ~/a.txt \"goodbye\"");
        assert_eq!(
            c.broker.authorize(&other, 7, Some(&nonce), now(&c)),
            Err(DenialReason::ApprovalMismatch)
        );
        // Different user -> wrong user.
        grant_all(&c, 8, false);
        assert_eq!(
            c.broker.authorize(&write, 8, Some(&nonce), now(&c)),
            Err(DenialReason::ApprovalWrongUser)
        );
        // Exact match -> consumed once.
        assert_eq!(
            c.broker.authorize(&write, 7, Some(&nonce), now(&c)),
            Ok(State::Running)
        );
        // Replay -> denied.
        assert_eq!(
            c.broker.authorize(&write, 7, Some(&nonce), now(&c)),
            Err(DenialReason::ApprovalReplayed)
        );
    }

    #[test]
    fn approvals_expire() {
        let c = ctx();
        grant_all(&c, 7, false);
        let write = cmd("file write ~/a.txt \"hello\"");
        let nonce = c.broker.request_approvals(
            &Plan {
                commands: vec![write.clone()],
                catalogue_version: 1,
            },
            7,
            now(&c),
        )[0]
        .clone()
        .unwrap();
        c.clock.advance(APPROVAL_TTL.as_secs() + 1);
        assert_eq!(
            c.broker.authorize(&write, 7, Some(&nonce), now(&c)),
            Err(DenialReason::ApprovalExpired)
        );
        assert_eq!(
            c.broker.authorize(&write, 7, Some("not-a-nonce"), now(&c)),
            Err(DenialReason::UnknownApproval)
        );
    }

    #[test]
    fn grants_expire() {
        let c = ctx();
        c.broker
            .grant(
                7,
                Grant {
                    scope: "system:read".into(),
                    expires_in: Some(10),
                    auto_approve_r2: false,
                    issued_at: 0,
                    profile: None,
                },
                now(&c),
            )
            .unwrap();
        let status = cmd("system status");
        assert_eq!(c.broker.decide(&status, 7, now(&c)), Decision::Allowed);
        c.clock.advance(11);
        assert!(matches!(
            c.broker.decide(&status, 7, now(&c)),
            Decision::Denied { .. }
        ));
    }

    #[test]
    fn revocation_invalidates_approvals_and_handles() {
        let c = ctx();
        grant_all(&c, 7, false);
        let write = cmd("file write ~/a.txt \"hello\"");
        let nonce = c.broker.request_approvals(
            &Plan {
                commands: vec![write.clone()],
                catalogue_version: 1,
            },
            7,
            now(&c),
        )[0]
        .clone()
        .unwrap();
        c.broker.handles.mint(
            "x",
            RefKind::Element,
            "browser:profile-a",
            7,
            serde_json::json!({"id": 1}),
            now(&c),
            HANDLE_TTL,
        );
        c.broker.revoke(7, Some("file:write")).unwrap();
        // The grant check fires first: the scope is simply no longer granted.
        assert!(matches!(
            c.broker.decide(&write, 7, now(&c)),
            Decision::Denied {
                reason: DenialReason::MissingScope(_)
            }
        ));
        // Even if the user re-grants the scope, the outstanding approval is dead.
        c.broker
            .grant(
                7,
                Grant {
                    scope: "file:write".into(),
                    expires_in: None,
                    auto_approve_r2: false,
                    issued_at: 0,
                    profile: None,
                },
                now(&c),
            )
            .unwrap();
        assert_eq!(
            c.broker.authorize(&write, 7, Some(&nonce), now(&c)),
            Err(DenialReason::ApprovalRevoked)
        );
        // Unrelated scopes survive.
        assert_eq!(
            c.broker.decide(&cmd("system status"), 7, now(&c)),
            Decision::Allowed
        );
        c.broker.revoke(7, None).unwrap();
        assert!(matches!(
            c.broker.decide(&cmd("system status"), 7, now(&c)),
            Decision::Denied { .. }
        ));
    }

    #[test]
    fn stop_blocks_new_work_and_resume_restores_it() {
        let c = ctx();
        grant_all(&c, 7, true);
        let status = cmd("system status");
        c.broker.stop.stop();
        assert_eq!(
            c.broker.decide(&status, 7, now(&c)),
            Decision::Denied {
                reason: DenialReason::Stopped
            }
        );
        assert_eq!(
            c.broker.authorize(&status, 7, None, now(&c)),
            Err(DenialReason::Stopped)
        );
        c.broker.stop.resume();
        assert_eq!(c.broker.decide(&status, 7, now(&c)), Decision::Allowed);
    }

    #[test]
    fn fails_closed_when_policy_state_is_unavailable() {
        let store = MemGrantStore::new();
        let broker = Broker::new(store, MemoryAudit::default());
        broker
            .grant(
                7,
                Grant {
                    scope: "system:read".into(),
                    expires_in: None,
                    auto_approve_r2: false,
                    issued_at: 0,
                    profile: None,
                },
                0,
            )
            .unwrap();
        let status = cmd("system status");
        assert_eq!(broker.decide(&status, 7, 0), Decision::Allowed);
        broker.grants.fail.store(true, Ordering::SeqCst);
        assert_eq!(
            broker.decide(&status, 7, 0),
            Decision::Denied {
                reason: DenialReason::PolicyUnavailable
            }
        );
    }

    #[test]
    fn handles_are_scoped_and_expire() {
        let c = ctx();
        c.broker.handles.mint(
            "add",
            RefKind::Element,
            "browser:profile-a",
            7,
            serde_json::json!(1),
            now(&c),
            HANDLE_TTL,
        );
        assert!(c
            .broker
            .handles
            .resolve("add", RefKind::Element, "browser:profile-a", 7, now(&c))
            .is_ok());
        // Cross-user.
        assert_eq!(
            c.broker
                .handles
                .resolve("add", RefKind::Element, "browser:profile-a", 8, now(&c)),
            Err(DenialReason::BadReference("add".into()))
        );
        // Cross-profile (scope).
        assert_eq!(
            c.broker
                .handles
                .resolve("add", RefKind::Element, "browser:profile-b", 7, now(&c)),
            Err(DenialReason::BadReference("add".into()))
        );
        // Wrong kind.
        assert_eq!(
            c.broker
                .handles
                .resolve("add", RefKind::Form, "browser:profile-a", 7, now(&c)),
            Err(DenialReason::BadReference("add".into()))
        );
        // Expired.
        c.clock.advance(HANDLE_TTL.as_secs() + 1);
        assert_eq!(
            c.broker
                .handles
                .resolve("add", RefKind::Element, "browser:profile-a", 7, now(&c)),
            Err(DenialReason::BadReference("add".into()))
        );
    }

    #[test]
    fn audit_records_never_contain_argument_values() {
        let audit = MemoryAudit::default();
        let broker = Broker::new(MemGrantStore::new(), audit);
        let c = cmd("file write ~/secret-path/notes.txt \"hunter2 password\"");
        broker
            .audit
            .append(&broker.audit_record(&c, 7, Some("nonce"), State::Completed, None, 0));
        let line = serde_json::to_string(&broker.audit.records.lock().unwrap()[0]).unwrap();
        assert!(line.contains("\"operation\":\"file.write\""));
        assert!(line.contains("\"target_class\":\"file\""));
        for secret in ["hunter2", "secret-path", "notes.txt"] {
            assert!(!line.contains(secret), "audit leaked {}", secret);
        }
    }

    #[test]
    fn preview_reports_data_flow_and_risk() {
        let c = ctx();
        grant_all(&c, 7, false);
        let plan =
            parse_program("system status\nfile write ~/a.txt \"x\"\npower shutdown\n").unwrap();
        let p = c.broker.preview(&plan, 7, now(&c));
        assert_eq!(p.requires_approval, 2);
        assert_eq!(p.max_risk, Risk::R3);
        assert_eq!(p.commands[0].decision, Decision::Allowed);
        assert_eq!(p.commands[0].data_flow, vec!["reads data".to_string()]);
        assert_eq!(p.commands[1].fcl, "file write ~/a.txt \"x\"");
        assert!(data_flow_text(&plan.commands[2]).contains("requires administrator authorization"));
    }
}
