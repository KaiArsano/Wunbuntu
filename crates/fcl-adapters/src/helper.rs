//! Privileged helper boundary.
//!
//! Privileged operations (R3) are never performed by the broker directly. The
//! broker invokes `/usr/libexec/fenestra-privileged-helper` (a small setuid C
//! program, see `helper/privileged-helper.c`) with a fixed operation name and
//! strictly validated arguments. The helper re-validates everything and
//! exposes no arbitrary-command path. On a desktop with Polkit the same
//! operations are additionally gated by the OS authorization dialog; the
//! helper is the narrowly scoped system service allowed by WUN-SVC-004.

use crate::AdapterError;
use async_trait::async_trait;

pub const HELPER_PATH: &str = "/usr/libexec/fenestra-privileged-helper";

/// The fixed operation set of the privileged helper.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PrivilegedOp {
    Poweroff,
    Reboot,
    Suspend,
    Hibernate,
    /// `apt-get install -y <package>`; package name is validated.
    AptInstall(String),
    AptRemove(String),
    AptUpgrade,
    Systemctl {
        action: &'static str,
        unit: String,
    },
    UserAdd(String),
    UserDel(String),
    Mount {
        device: String,
        mountpoint: String,
        fstype: String,
    },
    Umount(String),
    Format {
        device: String,
        fstype: String,
    },
    Brightness {
        device: String,
        percent: u8,
    },
}

impl PrivilegedOp {
    /// argv after the program name. Every element is a discrete argument.
    pub fn argv(&self) -> Vec<String> {
        match self {
            PrivilegedOp::Poweroff => vec!["poweroff".into()],
            PrivilegedOp::Reboot => vec!["reboot".into()],
            PrivilegedOp::Suspend => vec!["suspend".into()],
            PrivilegedOp::Hibernate => vec!["hibernate".into()],
            PrivilegedOp::AptInstall(p) => vec!["apt-install".into(), p.clone()],
            PrivilegedOp::AptRemove(p) => vec!["apt-remove".into(), p.clone()],
            PrivilegedOp::AptUpgrade => vec!["apt-upgrade".into()],
            PrivilegedOp::Systemctl { action, unit } => {
                vec![format!("systemctl-{}", action), unit.clone()]
            }
            PrivilegedOp::UserAdd(n) => vec!["user-add".into(), n.clone()],
            PrivilegedOp::UserDel(n) => vec!["user-delete".into(), n.clone()],
            PrivilegedOp::Mount {
                device,
                mountpoint,
                fstype,
            } => vec![
                "mount".into(),
                device.clone(),
                mountpoint.clone(),
                fstype.clone(),
            ],
            PrivilegedOp::Umount(d) => vec!["umount".into(), d.clone()],
            PrivilegedOp::Format { device, fstype } => {
                vec!["format".into(), device.clone(), fstype.clone()]
            }
            PrivilegedOp::Brightness { device, percent } => {
                vec!["brightness".into(), device.clone(), percent.to_string()]
            }
        }
    }
}

/// Validation shared with the C helper (which validates again).
pub fn valid_package_name(s: &str) -> bool {
    !s.is_empty()
        && s.len() <= 100
        && s.chars().enumerate().all(|(i, c)| {
            c.is_ascii_lowercase() || c.is_ascii_digit() || (i > 0 && "+-.".contains(c))
        })
        && s.chars().next().is_some_and(|c| c.is_ascii_alphanumeric())
}

pub fn valid_unit_name(s: &str) -> bool {
    !s.is_empty()
        && s.len() <= 128
        && s.chars()
            .all(|c| c.is_ascii_alphanumeric() || "_.@-".contains(c))
        && !s.starts_with('-')
}

pub fn valid_user_name(s: &str) -> bool {
    !s.is_empty()
        && s.len() <= 32
        && s.chars()
            .next()
            .is_some_and(|c| c.is_ascii_lowercase() || c == '_')
        && s.chars()
            .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || "_-".contains(c))
}

pub fn valid_device(s: &str) -> bool {
    let ok = |p: &str| p.chars().all(|c| c.is_ascii_alphanumeric()) && !p.is_empty();
    if let Some(rest) = s.strip_prefix("/dev/sd") {
        return ok(rest)
            && rest
                .chars()
                .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit());
    }
    if let Some(rest) = s.strip_prefix("/dev/vd") {
        return ok(rest);
    }
    if let Some(rest) = s.strip_prefix("/dev/nvme") {
        return ok(rest);
    }
    if let Some(rest) = s.strip_prefix("/dev/mmcblk") {
        return ok(rest);
    }
    s == "/dev/sr0"
}

pub fn valid_mountpoint(s: &str) -> bool {
    (s.starts_with("/media/") || s.starts_with("/mnt/"))
        && s.len() < 256
        && !s.contains("..")
        && s.chars().all(|c| c.is_ascii_graphic() && c != ' ')
}

#[async_trait]
pub trait PrivilegedHelper: Send + Sync {
    /// Run one fixed privileged operation. Returns the helper's combined output.
    async fn exec(&self, op: &PrivilegedOp, approval_nonce: &str) -> Result<String, AdapterError>;
    fn available(&self) -> bool;
}

/// Spawns the real setuid helper.
pub struct HelperClient {
    pub path: String,
}

impl HelperClient {
    pub fn new() -> Self {
        Self {
            path: HELPER_PATH.to_string(),
        }
    }
}

impl Default for HelperClient {
    fn default() -> Self {
        Self::new()
    }
}

#[async_trait]
impl PrivilegedHelper for HelperClient {
    async fn exec(&self, op: &PrivilegedOp, approval_nonce: &str) -> Result<String, AdapterError> {
        let argv = op.argv();
        let mut cmd = tokio::process::Command::new(&self.path);
        cmd.arg("--approval")
            .arg(approval_nonce)
            .args(&argv)
            .env_remove("LD_PRELOAD")
            .env("LC_ALL", "C.UTF-8");
        let out = cmd.output().await.map_err(|e| {
            AdapterError::unsupported(format!("privileged helper unavailable: {}", e))
        })?;
        let text = crate::output_text(&out);
        if out.status.success() {
            Ok(text)
        } else {
            Err(AdapterError::failed(format!(
                "OS authorization refused or operation failed: {}",
                text
            )))
        }
    }
    fn available(&self) -> bool {
        std::path::Path::new(&self.path).is_file()
    }
}

/// In-memory helper used by tests: records operations, performs nothing.
pub struct MockHelper {
    pub ops: std::sync::Mutex<Vec<PrivilegedOp>>,
    pub ok: bool,
}
impl MockHelper {
    pub fn new(ok: bool) -> Self {
        Self {
            ops: std::sync::Mutex::new(vec![]),
            ok,
        }
    }
}
#[async_trait]
impl PrivilegedHelper for MockHelper {
    async fn exec(&self, op: &PrivilegedOp, _nonce: &str) -> Result<String, AdapterError> {
        self.ops.lock().unwrap().push(op.clone());
        if self.ok {
            Ok("ok".into())
        } else {
            Err(AdapterError::failed("authorization refused"))
        }
    }
    fn available(&self) -> bool {
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn helper_arguments_are_discrete_and_validated() {
        assert!(valid_package_name(
            "org.example.Editor".to_lowercase().as_str()
        ));
        assert!(valid_package_name("firefox"));
        assert!(!valid_package_name("firefox; rm -rf /"));
        assert!(!valid_package_name("-y"));
        assert!(!valid_package_name(""));
        assert!(valid_unit_name("ssh.service"));
        assert!(!valid_unit_name("--force"));
        assert!(valid_user_name("alice"));
        assert!(!valid_user_name("root; x"));
        assert!(valid_device("/dev/sdb1"));
        assert!(!valid_device("/dev/sdb; rm"));
        assert!(!valid_device("/dev"));
        assert!(valid_mountpoint("/media/usb"));
        assert!(!valid_mountpoint("/etc"));
        assert!(!valid_mountpoint("/media/../etc"));
    }

    #[test]
    fn argv_never_contains_shell_metacharacters_from_callers() {
        let op = PrivilegedOp::AptInstall("firefox".into());
        assert_eq!(op.argv(), vec!["apt-install", "firefox"]);
        let op = PrivilegedOp::Systemctl {
            action: "restart",
            unit: "ssh.service".into(),
        };
        assert_eq!(op.argv(), vec!["systemctl-restart", "ssh.service"]);
    }
}
