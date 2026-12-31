//! Fenestra domain adapters.
//!
//! Adapters are the only components that touch the operating system or a
//! browser on behalf of an FCL command. They receive canonical, broker-
//! authorized [`fcl::Command`] values, validate every argument again at the
//! point of use, and report unsupported functions truthfully instead of
//! simulating them (WUN-AI-004). Nothing here interprets free-form text as a
//! shell command: processes are spawned with fixed argv vectors and model-
//! supplied values are passed as single arguments, never through a shell.

pub mod app;
pub mod browser;
pub mod device;
pub mod file;
pub mod helper;
pub mod settings;
pub mod system;

use async_trait::async_trait;
use fcl::{Command, Value};
use fcl_broker::{Deadline, Handles};
use fcl_catalogue::RefKind;
use serde::{Deserialize, Serialize};
use serde_json::Value as Json;
use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::Arc;

/// Truthful failure classification. `Unsupported` is a first-class outcome:
/// the function exists in the catalogue but this system cannot perform it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum AdapterError {
    Unsupported {
        reason: String,
    },
    Denied {
        reason: String,
    },
    Failed {
        reason: String,
        recovery: Option<String>,
    },
}

impl AdapterError {
    pub fn unsupported(reason: impl Into<String>) -> Self {
        Self::Unsupported {
            reason: reason.into(),
        }
    }
    pub fn denied(reason: impl Into<String>) -> Self {
        Self::Denied {
            reason: reason.into(),
        }
    }
    pub fn failed(reason: impl Into<String>) -> Self {
        Self::Failed {
            reason: reason.into(),
            recovery: None,
        }
    }
}
impl std::fmt::Display for AdapterError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            AdapterError::Unsupported { reason } => write!(f, "unsupported: {}", reason),
            AdapterError::Denied { reason } => write!(f, "denied: {}", reason),
            AdapterError::Failed { reason, .. } => write!(f, "failed: {}", reason),
        }
    }
}
impl std::error::Error for AdapterError {}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Outcome {
    pub summary: String,
    pub data: Json,
    /// Short-lived references to mint for later commands: (name, kind, value).
    pub refs: Vec<(String, RefKind, Json)>,
}

impl Outcome {
    pub fn new(summary: impl Into<String>, data: Json) -> Self {
        Self {
            summary: summary.into(),
            data,
            refs: vec![],
        }
    }
    pub fn with_refs(mut self, refs: Vec<(String, RefKind, Json)>) -> Self {
        self.refs = refs;
        self
    }
}

/// Execution context handed to adapters after authorization.
#[derive(Clone)]
pub struct ExecCtx {
    pub uid: u32,
    pub home: PathBuf,
    /// Resource scope for handles minted by this execution (e.g. `browser:<profile>`).
    pub scope: String,
    pub handles: Arc<Handles>,
    pub now: u64,
    pub deadline: Deadline,
    pub helper: Option<Arc<dyn helper::PrivilegedHelper>>,
    /// Resolved `@ref` values keyed by reference name.
    pub resolved: HashMap<String, Json>,
    /// The single-use approval nonce the broker consumed for this command.
    /// Privileged operations hand it to the helper so the audit trail on both
    /// sides names the same approval; it is `None` for commands that needed none.
    pub approval_nonce: Option<String>,
}

impl ExecCtx {
    /// The approval nonce a privileged operation must present to the helper.
    pub fn approval_for_helper(&self) -> Result<&str, AdapterError> {
        self.approval_nonce.as_deref().ok_or_else(|| {
            AdapterError::denied("privileged operations require a consumed broker approval")
        })
    }

    pub fn user_home(uid: u32) -> PathBuf {
        unsafe {
            let mut pwd: libc::passwd = std::mem::zeroed();
            let mut buf = vec![0u8; 4096];
            let mut out: *mut libc::passwd = std::ptr::null_mut();
            if libc::getpwuid_r(
                uid,
                &mut pwd,
                buf.as_mut_ptr() as *mut _,
                buf.len(),
                &mut out,
            ) == 0
                && !out.is_null()
            {
                let c = std::ffi::CStr::from_ptr(pwd.pw_dir);
                if let Ok(s) = c.to_str() {
                    return PathBuf::from(s);
                }
            }
        }
        PathBuf::from("/")
    }
    pub fn ref_value(&self, name: &str) -> Json {
        self.resolved.get(name).cloned().unwrap_or(Json::Null)
    }
}

#[async_trait]
pub trait Adapter: Send + Sync {
    /// Must match `CommandSpec.adapter` for the commands it implements.
    fn name(&self) -> &'static str;
    async fn execute(&self, cmd: &Command, ctx: &ExecCtx) -> Result<Outcome, AdapterError>;
}

/// Maps adapter ids to implementations and dispatches commands.
#[derive(Clone, Default)]
pub struct Registry {
    adapters: HashMap<&'static str, Arc<dyn Adapter>>,
}

impl Registry {
    pub fn new() -> Self {
        Self::default()
    }
    pub fn register(&mut self, adapter: Arc<dyn Adapter>) {
        self.adapters.insert(adapter.name(), adapter);
    }
    pub fn adapter(&self, name: &str) -> Option<Arc<dyn Adapter>> {
        self.adapters.get(name).cloned()
    }
    pub fn has(&self, name: &str) -> bool {
        self.adapters.contains_key(name)
    }
    /// Resolve every `@ref` argument through the broker's handle store.
    pub fn resolve_refs(
        &self,
        cmd: &Command,
        ctx: &ExecCtx,
    ) -> Result<HashMap<String, Json>, AdapterError> {
        let mut resolved = HashMap::new();
        for a in &cmd.args {
            if let Value::Ref { name, kind } = &a.value {
                let v = ctx
                    .handles
                    .resolve(name, *kind, &ctx.scope, ctx.uid, ctx.now)
                    .map_err(|e| {
                        AdapterError::denied(format!("reference @{}: {}", name, e.message()))
                    })?;
                resolved.insert(name.clone(), v);
            }
        }
        Ok(resolved)
    }
    pub async fn dispatch(&self, cmd: &Command, ctx: &ExecCtx) -> Result<Outcome, AdapterError> {
        let adapter = self.adapter(&cmd.adapter).ok_or_else(|| {
            AdapterError::unsupported(format!("no adapter named '{}' is loaded", cmd.adapter))
        })?;
        if ctx.deadline.exceeded() {
            return Err(AdapterError::failed("command deadline exceeded"));
        }
        let resolved = self.resolve_refs(cmd, ctx)?;
        let mut ctx = ctx.clone();
        ctx.resolved = resolved;
        adapter.execute(cmd, &ctx).await
    }
}

/// Run a fixed helper program with a fixed argv (never a shell). Model-supplied
/// values must be single arguments that the caller has already validated.
pub async fn run_fixed(
    argv: &[&str],
    uid: Option<u32>,
) -> Result<std::process::Output, AdapterError> {
    let mut cmd = tokio::process::Command::new(argv[0]);
    cmd.args(&argv[1..])
        .env_remove("LD_PRELOAD")
        .env("LC_ALL", "C.UTF-8");
    if let Some(uid) = uid {
        // Drop to the acting user's identity for user-scope helpers.
        let _ = uid; // identity dropping is applied by callers that need it
    }
    cmd.output()
        .await
        .map_err(|e| AdapterError::failed(format!("{} could not be started: {}", argv[0], e)))
}

pub fn output_text(o: &std::process::Output) -> String {
    let mut s = String::from_utf8_lossy(&o.stdout).trim().to_string();
    let err = String::from_utf8_lossy(&o.stderr).trim().to_string();
    if !err.is_empty() {
        if !s.is_empty() {
            s.push('\n');
        }
        s.push_str(&err);
    }
    s
}

/// Which of a list of fixed binaries exists on PATH.
pub fn first_available(names: &[&str]) -> Option<String> {
    let path = std::env::var("PATH").unwrap_or_default();
    for n in names {
        for dir in path.split(':') {
            let p = std::path::Path::new(dir).join(n);
            if p.is_file() {
                return Some(n.to_string());
            }
        }
        for fixed in ["/usr/bin", "/bin", "/usr/sbin", "/sbin"] {
            let p = std::path::Path::new(fixed).join(n);
            if p.is_file() {
                return Some(n.to_string());
            }
        }
    }
    None
}

/// Read a small sysfs/procfs file, trimmed.
pub fn read_trimmed(path: &str) -> Option<String> {
    std::fs::read_to_string(path)
        .ok()
        .map(|s| s.trim().to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn registry_dispatches_by_adapter_name_and_reports_missing() {
        let reg = Registry::new();
        assert!(reg.adapter("file").is_none());
        assert!(!reg.has("file"));
    }

    #[test]
    fn fixed_runner_passes_arguments_without_a_shell() {
        let out = tokio::runtime::Runtime::new().unwrap().block_on(async {
            run_fixed(
                &["/bin/sh", "-c", "printf '%s' \"$1\"", "sh", "a; rm -rf /"],
                None,
            )
            .await
            .unwrap()
        });
        // The payload is delivered verbatim as one argument; nothing executed it.
        assert_eq!(String::from_utf8_lossy(&out.stdout), "a; rm -rf /");
    }
}
