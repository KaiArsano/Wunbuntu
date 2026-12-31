//! System-facing adapters: `system`, `process`, `service`, `user`, `session`,
//! `diagnostics`, `update` and `recovery`. They read procfs/sysfs and call
//! fixed system binaries with fixed argv; privileged transitions go through
//! the helper. Unsupported functions (no compositor, no network backend) are
//! reported as such.

use crate::{helper::PrivilegedOp, Adapter, AdapterError, ExecCtx, Outcome};
use async_trait::async_trait;
use fcl::Command;
use serde_json::{json, Value as Json};

pub fn os_release() -> std::collections::BTreeMap<String, String> {
    let mut m = std::collections::BTreeMap::new();
    if let Ok(s) = std::fs::read_to_string("/etc/os-release") {
        for line in s.lines() {
            if let Some((k, v)) = line.split_once('=') {
                m.insert(k.to_string(), v.trim_matches('"').to_string());
            }
        }
    }
    m
}

pub fn uname() -> Json {
    unsafe {
        let mut u: libc::utsname = std::mem::zeroed();
        if libc::uname(&mut u) == 0 {
            let s = |a: &[libc::c_char]| {
                std::ffi::CStr::from_ptr(a.as_ptr())
                    .to_string_lossy()
                    .to_string()
            };
            json!({"sysname": s(&u.sysname), "nodename": s(&u.nodename), "release": s(&u.release), "version": s(&u.version), "machine": s(&u.machine)})
        } else {
            Json::Null
        }
    }
}

fn meminfo() -> Json {
    let mut info = std::collections::BTreeMap::<String, u64>::new();
    if let Ok(s) = std::fs::read_to_string("/proc/meminfo") {
        for line in s.lines() {
            let mut it = line.split_whitespace();
            if let (Some(k), Some(v)) = (it.next(), it.next()) {
                if let Ok(n) = v.parse::<u64>() {
                    info.insert(k.trim_end_matches(':').to_string(), n * 1024);
                }
            }
        }
    }
    let total = *info.get("MemTotal").unwrap_or(&0);
    let avail = *info.get("MemAvailable").unwrap_or(&0);
    json!({"total_bytes": total, "available_bytes": avail, "used_bytes": total.saturating_sub(avail), "swap_total_bytes": *info.get("SwapTotal").unwrap_or(&0)})
}

fn loadavg() -> Json {
    let s = crate::read_trimmed("/proc/loadavg").unwrap_or_default();
    let v: Vec<&str> = s.split_whitespace().collect();
    json!({"one": v.first().and_then(|x| x.parse::<f64>().ok()), "five": v.get(1).and_then(|x| x.parse::<f64>().ok()), "fifteen": v.get(2).and_then(|x| x.parse::<f64>().ok())})
}

pub struct SystemAdapter;
#[async_trait]
impl Adapter for SystemAdapter {
    fn name(&self) -> &'static str {
        "system"
    }
    async fn execute(&self, cmd: &Command, _ctx: &ExecCtx) -> Result<Outcome, AdapterError> {
        match cmd.verb.as_str() {
            "status" => {
                let uptime = crate::read_trimmed("/proc/uptime")
                    .and_then(|s| {
                        s.split_whitespace()
                            .next()
                            .and_then(|x| x.parse::<f64>().ok())
                    })
                    .unwrap_or(0.0);
                let cpu = std::thread::available_parallelism()
                    .map(|n| n.get())
                    .unwrap_or(1);
                let failed = failed_units().await;
                Ok(Outcome::new(
                    "system status",
                    json!({
                        "uptime_seconds": uptime as u64,
                        "load": loadavg(),
                        "memory": meminfo(),
                        "cpu_count": cpu,
                        "hostname": crate::read_trimmed("/proc/sys/kernel/hostname"),
                        "kernel": crate::read_trimmed("/proc/sys/kernel/osrelease"),
                        "failed_units": failed,
                    }),
                ))
            }
            "info" => Ok(Outcome::new(
                "system information",
                json!({"os": os_release(), "uname": uname()}),
            )),
            "notify" => {
                let bin = crate::first_available(&["notify-send"]).ok_or_else(|| {
                    AdapterError::unsupported("no notification daemon is installed")
                })?;
                let summary = cmd.arg("summary").and_then(|v| v.as_str()).unwrap_or("");
                let body = cmd.arg("body").and_then(|v| v.as_str()).unwrap_or("");
                let out = crate::run_fixed(&[&bin, summary, body], None).await?;
                if out.status.success() {
                    Ok(Outcome::new(
                        "notification shown",
                        json!({"summary": summary}),
                    ))
                } else {
                    Err(AdapterError::failed(crate::output_text(&out)))
                }
            }
            other => Err(AdapterError::unsupported(format!(
                "system adapter does not implement '{}'",
                other
            ))),
        }
    }
}

pub async fn failed_units() -> Vec<String> {
    match crate::first_available(&["systemctl"]) {
        Some(bin) => {
            let out = match crate::run_fixed(
                &[&bin, "--failed", "--no-legend", "--plain", "--no-pager"],
                None,
            )
            .await
            {
                Ok(o) => o,
                Err(_) => return vec![],
            };
            String::from_utf8_lossy(&out.stdout)
                .lines()
                .filter_map(|l| l.split_whitespace().next().map(str::to_string))
                .collect()
        }
        None => vec![],
    }
}

/// One process row from /proc/<pid>/stat.
pub fn process_table(uid_filter: Option<u32>) -> Vec<Json> {
    let mut rows = Vec::new();
    let Ok(rd) = std::fs::read_dir("/proc") else {
        return rows;
    };
    for e in rd.flatten() {
        let name = e.file_name().to_string_lossy().to_string();
        let Ok(pid) = name.parse::<i64>() else {
            continue;
        };
        let Ok(stat) = std::fs::read_to_string(format!("/proc/{}/stat", pid)) else {
            continue;
        };
        let (left, right) = match (stat.rfind('('), stat.rfind(')')) {
            (Some(l), Some(r)) if r > l => (&stat[..l], &stat[r + 2..]),
            _ => continue,
        };
        let comm = stat[left.len() + 1..stat.rfind(')').unwrap_or(0)].to_string();
        let fields: Vec<&str> = right.split_whitespace().collect();
        let ppid = fields
            .get(1)
            .and_then(|s| s.parse::<i64>().ok())
            .unwrap_or(0);
        let state = fields.first().copied().unwrap_or("?").to_string();
        let rss_pages = fields
            .get(21)
            .and_then(|s| s.parse::<u64>().ok())
            .unwrap_or(0);
        let utime = fields
            .get(11)
            .and_then(|s| s.parse::<u64>().ok())
            .unwrap_or(0);
        let stime = fields
            .get(12)
            .and_then(|s| s.parse::<u64>().ok())
            .unwrap_or(0);
        // uid is in /proc/<pid>/status, not stat (Uid:\treal\teffective\tsaved\tfs).
        let user = std::fs::read_to_string(format!("/proc/{}/status", pid))
            .ok()
            .and_then(|t| {
                t.lines()
                    .find(|l| l.starts_with("Uid:"))
                    .and_then(|l| l.split_whitespace().nth(1))
                    .and_then(|u| u.parse::<u32>().ok())
            });
        let rss_bytes = rss_pages * 4096;
        if let Some(u) = uid_filter {
            if user != Some(u) {
                continue;
            }
        }
        rows.push(json!({"pid": pid, "name": comm, "state": state, "ppid": ppid, "uid": user, "rss_bytes": rss_bytes, "cpu_ticks": utime + stime}));
    }
    rows.sort_by_key(|r| -(r["rss_bytes"].as_i64().unwrap_or(0)));
    rows
}

pub struct ProcessAdapter;
#[async_trait]
impl Adapter for ProcessAdapter {
    fn name(&self) -> &'static str {
        "process"
    }
    async fn execute(&self, cmd: &Command, ctx: &ExecCtx) -> Result<Outcome, AdapterError> {
        match cmd.verb.as_str() {
            "list" => {
                let rows = process_table(None);
                Ok(Outcome::new(
                    format!("{} processes", rows.len()),
                    json!({"processes": rows}),
                ))
            }
            "info" => {
                let pid = cmd
                    .arg("pid")
                    .and_then(|v| match v {
                        fcl::Value::Int(i) => Some(*i),
                        _ => None,
                    })
                    .ok_or_else(|| AdapterError::denied("pid must be an integer"))?;
                let rows = process_table(None)
                    .into_iter()
                    .find(|r| r["pid"] == pid)
                    .ok_or_else(|| AdapterError::failed(format!("no process with pid {}", pid)))?;
                Ok(Outcome::new(format!("process {}", pid), rows))
            }
            "kill" => {
                let pid = cmd
                    .arg("pid")
                    .and_then(|v| match v {
                        fcl::Value::Int(i) => Some(*i),
                        _ => None,
                    })
                    .ok_or_else(|| AdapterError::denied("pid must be an integer"))?;
                let row = process_table(None)
                    .into_iter()
                    .find(|r| r["pid"] == pid)
                    .ok_or_else(|| AdapterError::failed(format!("no process with pid {}", pid)))?;
                // Only the acting user's own processes; never PID 1 or the broker itself.
                if row["uid"].as_u64() != Some(ctx.uid as u64)
                    || pid <= 1
                    || pid as u32 == std::process::id()
                {
                    return Err(AdapterError::denied(
                        "only your own processes can be terminated",
                    ));
                }
                let r = unsafe { libc::kill(pid as libc::pid_t, libc::SIGTERM) };
                if r == 0 {
                    Ok(Outcome::new(
                        format!("sent SIGTERM to process {}", pid),
                        json!({"pid": pid, "signal": "SIGTERM"}),
                    ))
                } else {
                    Err(AdapterError::failed(
                        std::io::Error::last_os_error().to_string(),
                    ))
                }
            }
            other => Err(AdapterError::unsupported(format!(
                "process adapter does not implement '{}'",
                other
            ))),
        }
    }
}

pub struct ServiceAdapter;
#[async_trait]
impl Adapter for ServiceAdapter {
    fn name(&self) -> &'static str {
        "service"
    }
    async fn execute(&self, cmd: &Command, ctx: &ExecCtx) -> Result<Outcome, AdapterError> {
        let bin = crate::first_available(&["systemctl"])
            .ok_or_else(|| AdapterError::unsupported("systemd is not running on this system"))?;
        let unit = |n: &str| -> Result<String, AdapterError> {
            let u = cmd
                .arg(n)
                .and_then(|v| v.as_str())
                .unwrap_or("")
                .to_string();
            if crate::helper::valid_unit_name(&u) {
                Ok(if u.contains('.') {
                    u
                } else {
                    format!("{}.service", u)
                })
            } else {
                Err(AdapterError::denied("invalid unit name"))
            }
        };
        match cmd.verb.as_str() {
            "list" => {
                let out = crate::run_fixed(
                    &[
                        &bin,
                        "list-units",
                        "--type=service",
                        "--all",
                        "--no-legend",
                        "--plain",
                        "--no-pager",
                    ],
                    None,
                )
                .await?;
                let units: Vec<Json> = String::from_utf8_lossy(&out.stdout).lines().map(|l| {
                    let f: Vec<&str> = l.split_whitespace().collect();
                    json!({"unit": f.first(), "load": f.get(1), "active": f.get(2), "sub": f.get(3), "description": f.get(4..).map(|d| d.join(" "))})
                }).collect();
                Ok(Outcome::new(
                    format!("{} service units", units.len()),
                    json!({"units": units}),
                ))
            }
            "status" => {
                let u = unit("unit")?;
                let out = crate::run_fixed(
                    &[
                        &bin,
                        "show",
                        &u,
                        "--no-pager",
                        "-p",
                        "ActiveState,SubState,Description,MainPID",
                    ],
                    None,
                )
                .await?;
                Ok(Outcome::new(
                    format!("status of {}", u),
                    json!({"unit": u, "status": crate::output_text(&out)}),
                ))
            }
            "start" | "stop" | "restart" => {
                let u = unit("unit")?;
                let helper = ctx.helper.clone().ok_or_else(|| {
                    AdapterError::unsupported("no OS authorization helper is available")
                })?;
                let action = match cmd.verb.as_str() {
                    "start" => "start",
                    "stop" => "stop",
                    _ => "restart",
                };
                let text = helper
                    .exec(
                        &PrivilegedOp::Systemctl {
                            action,
                            unit: u.clone(),
                        },
                        "service",
                    )
                    .await?;
                Ok(Outcome::new(
                    format!("{} {}", action, u),
                    json!({"unit": u, "action": action, "detail": text}),
                ))
            }
            other => Err(AdapterError::unsupported(format!(
                "service adapter does not implement '{}'",
                other
            ))),
        }
    }
}

pub fn passwd_rows() -> Vec<Json> {
    let mut rows = Vec::new();
    if let Ok(s) = std::fs::read_to_string("/etc/passwd") {
        for line in s.lines() {
            let f: Vec<&str> = line.split(':').collect();
            if f.len() >= 6 {
                let uid = f[2].parse::<u32>().unwrap_or(u32::MAX);
                rows.push(
                    json!({"name": f[0], "uid": uid, "gid": f[3], "home": f[5], "shell": f[6]}),
                );
            }
        }
    }
    rows
}

pub struct UserAdapter;
#[async_trait]
impl Adapter for UserAdapter {
    fn name(&self) -> &'static str {
        "user"
    }
    async fn execute(&self, cmd: &Command, ctx: &ExecCtx) -> Result<Outcome, AdapterError> {
        match cmd.verb.as_str() {
            "whoami" => {
                let name = passwd_rows()
                    .into_iter()
                    .find(|r| r["uid"] == ctx.uid)
                    .and_then(|r| r["name"].as_str().map(str::to_string))
                    .unwrap_or_else(|| format!("uid {}", ctx.uid));
                Ok(Outcome::new(
                    format!("acting as {}", name),
                    json!({"uid": ctx.uid, "name": name, "home": ctx.home}),
                ))
            }
            "list" => {
                let rows: Vec<Json> = passwd_rows()
                    .into_iter()
                    .filter(|r| r["uid"].as_u64().is_some_and(|u| u == 0 || u >= 1000))
                    .collect();
                Ok(Outcome::new(
                    format!("{} accounts", rows.len()),
                    json!({"users": rows}),
                ))
            }
            "create" | "delete" => {
                let name = cmd
                    .arg("name")
                    .and_then(|v| v.as_str())
                    .unwrap_or("")
                    .to_string();
                if !crate::helper::valid_user_name(&name) || name == "root" {
                    return Err(AdapterError::denied("invalid account name"));
                }
                let helper = ctx.helper.clone().ok_or_else(|| {
                    AdapterError::unsupported("no OS authorization helper is available")
                })?;
                let op = if cmd.verb == "create" {
                    PrivilegedOp::UserAdd(name.clone())
                } else {
                    PrivilegedOp::UserDel(name.clone())
                };
                let text = helper.exec(&op, ctx.approval_for_helper()?).await?;
                Ok(Outcome::new(
                    format!("{} account {}", cmd.verb, name),
                    json!({"name": name, "detail": text}),
                ))
            }
            other => Err(AdapterError::unsupported(format!(
                "user adapter does not implement '{}'",
                other
            ))),
        }
    }
}

pub struct SessionAdapter;
#[async_trait]
impl Adapter for SessionAdapter {
    fn name(&self) -> &'static str {
        "session"
    }
    async fn execute(&self, cmd: &Command, ctx: &ExecCtx) -> Result<Outcome, AdapterError> {
        let bin = crate::first_available(&["loginctl"])
            .ok_or_else(|| AdapterError::unsupported("no session manager is available"))?;
        match cmd.verb.as_str() {
            "lock" => {
                let out = crate::run_fixed(&[&bin, "lock-sessions"], None).await?;
                if out.status.success() {
                    Ok(Outcome::new("lock requested", json!({})))
                } else {
                    Err(AdapterError::unsupported(format!(
                        "session lock needs a graphical session: {}",
                        crate::output_text(&out)
                    )))
                }
            }
            "logout" => {
                let name = passwd_rows()
                    .into_iter()
                    .find(|r| r["uid"] == ctx.uid)
                    .and_then(|r| r["name"].as_str().map(str::to_string))
                    .unwrap_or_default();
                let out = crate::run_fixed(&[&bin, "terminate-user", &name], None).await?;
                if out.status.success() {
                    Ok(Outcome::new(
                        "session termination requested",
                        json!({"user": name}),
                    ))
                } else {
                    Err(AdapterError::failed(crate::output_text(&out)))
                }
            }
            other => Err(AdapterError::unsupported(format!(
                "session adapter does not implement '{}'",
                other
            ))),
        }
    }
}

pub struct DiagnosticsAdapter;
#[async_trait]
impl Adapter for DiagnosticsAdapter {
    fn name(&self) -> &'static str {
        "diagnostics"
    }
    async fn execute(&self, cmd: &Command, _ctx: &ExecCtx) -> Result<Outcome, AdapterError> {
        match cmd.verb.as_str() {
            "run" => {
                let disk = disk_usage("/");
                let mem = meminfo();
                let failed = failed_units().await;
                let health = if failed.is_empty() { "ok" } else { "degraded" };
                Ok(Outcome::new(
                    format!("system health: {}", health),
                    json!({"health": health, "failed_units": failed, "root_filesystem": disk, "memory": mem, "load": loadavg()}),
                ))
            }
            "network" => network_diagnostics().await,
            other => Err(AdapterError::unsupported(format!(
                "diagnostics adapter does not implement '{}'",
                other
            ))),
        }
    }
}

pub fn disk_usage(path: &str) -> Json {
    use std::os::unix::ffi::OsStrExt;
    let c = std::ffi::CString::new(std::path::Path::new(path).as_os_str().as_bytes()).unwrap();
    let mut st: libc::statvfs = unsafe { std::mem::zeroed() };
    let r = unsafe { libc::statvfs(c.as_ptr(), &mut st) };
    if r != 0 {
        return json!({"error": "statvfs failed"});
    }
    let total = st.f_blocks as u64 * st.f_frsize as u64;
    let free = st.f_bavail as u64 * st.f_frsize as u64;
    json!({"path": path, "total_bytes": total, "free_bytes": free, "used_bytes": total.saturating_sub(free)})
}

pub async fn network_diagnostics() -> Result<Outcome, AdapterError> {
    let mut stages: std::collections::BTreeMap<String, Json> = Default::default();
    // Link: carrier on any non-loopback interface.
    let links: Vec<String> = std::fs::read_dir("/sys/class/net")
        .map(|rd| {
            rd.flatten()
                .map(|e| e.file_name().to_string_lossy().to_string())
                .collect()
        })
        .unwrap_or_default();
    let carrier = links.iter().filter(|l| l.as_str() != "lo").any(|l| {
        crate::read_trimmed(&format!("/sys/class/net/{}/carrier", l)).as_deref() == Some("1")
    });
    stages.insert("link".into(), json!({"ok": carrier, "interfaces": links}));
    // Address: any non-loopback IPv4 in /proc/net/fib_trie or via `ip`.
    let has_addr = crate::first_available(&["ip"])
        .map(|bin| {
            std::process::Command::new(&bin)
                .args(["-4", "-o", "addr", "show", "scope", "global"])
                .output()
                .map(|o| !String::from_utf8_lossy(&o.stdout).trim().is_empty())
                .unwrap_or(false)
        })
        .unwrap_or(false);
    stages.insert("address".into(), json!({"ok": has_addr}));
    // Route: default route present.
    let has_route = std::fs::read_to_string("/proc/net/route")
        .map(|s| {
            s.lines()
                .skip(1)
                .any(|l| l.split_whitespace().nth(1) == Some("00000000"))
        })
        .unwrap_or(false);
    stages.insert("route".into(), json!({"ok": has_route}));
    // DNS: resolvers configured (names only, never credentials).
    let dns: Vec<String> = std::fs::read_to_string("/etc/resolv.conf")
        .map(|s| {
            s.lines()
                .filter_map(|l| l.strip_prefix("nameserver ").map(str::to_string))
                .collect()
        })
        .unwrap_or_default();
    stages.insert("dns".into(), json!({"ok": !dns.is_empty(), "servers": dns}));
    // Remote service: HTTP reachability of the configured package mirror.
    let remote_ok = has("curl")
        && std::process::Command::new("curl")
            .args([
                "-sS",
                "-o",
                "/dev/null",
                "-m",
                "8",
                "-I",
                "http://archive.ubuntu.com/ubuntu/",
            ])
            .output()
            .map(|o| o.status.success())
            .unwrap_or(false);
    stages.insert("remote_service".into(), json!({"ok": remote_ok}));
    let failed_stages: Vec<String> = stages
        .iter()
        .filter(|(_, v)| v["ok"] == false)
        .map(|(k, _)| k.clone())
        .collect();
    Ok(Outcome::new(
        if failed_stages.is_empty() {
            "network reachable".to_string()
        } else {
            format!("network problem at stage(s): {}", failed_stages.join(", "))
        },
        json!({"stages": stages, "failed": failed_stages}),
    ))
}

fn has(bin: &str) -> bool {
    crate::first_available(&[bin]).is_some()
}

pub struct UpdateAdapter;
#[async_trait]
impl Adapter for UpdateAdapter {
    fn name(&self) -> &'static str {
        "update"
    }
    async fn execute(&self, cmd: &Command, ctx: &ExecCtx) -> Result<Outcome, AdapterError> {
        match cmd.verb.as_str() {
            "check" => {
                let bin = crate::first_available(&["apt"])
                    .ok_or_else(|| AdapterError::unsupported("APT is not installed"))?;
                let out =
                    crate::run_fixed(&[&bin, "list", "--upgradable", "--no-notice"], None).await?;
                let upgradable: Vec<String> = String::from_utf8_lossy(&out.stdout)
                    .lines()
                    .filter(|l| l.contains("[") && l.ends_with("]"))
                    .map(str::to_string)
                    .collect();
                let lists_age = std::fs::metadata("/var/lib/apt/lists")
                    .and_then(|m| m.modified())
                    .ok()
                    .and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok())
                    .map(|d| d.as_secs());
                Ok(Outcome::new(
                    format!("{} package(s) can be upgraded", upgradable.len()),
                    json!({"upgradable": upgradable, "lists_updated_unix": lists_age}),
                ))
            }
            "apply" => {
                let helper = ctx.helper.clone().ok_or_else(|| {
                    AdapterError::unsupported("no OS authorization helper is available")
                })?;
                let text = helper.exec(&PrivilegedOp::AptUpgrade, "update").await?;
                Ok(Outcome::new("updates applied", json!({"detail": text})))
            }
            other => Err(AdapterError::unsupported(format!(
                "update adapter does not implement '{}'",
                other
            ))),
        }
    }
}

pub struct RecoveryAdapter;
#[async_trait]
impl Adapter for RecoveryAdapter {
    fn name(&self) -> &'static str {
        "recovery"
    }
    async fn execute(&self, cmd: &Command, _ctx: &ExecCtx) -> Result<Outcome, AdapterError> {
        match cmd.verb.as_str() {
            "list" => {
                let dir = ["/usr/lib/modules", "/lib/modules"].into_iter().find(|p| std::path::Path::new(p).is_dir()).unwrap_or("/lib/modules");
                let kernels: Vec<String> = std::fs::read_dir(dir).map(|rd| rd.flatten().map(|e| e.file_name().to_string_lossy().to_string()).collect::<Vec<_>>()).unwrap_or_default();
                let current = crate::read_trimmed("/proc/sys/kernel/osrelease").unwrap_or_default();
                Ok(Outcome::new(format!("{} installed kernel(s)", kernels.len()), json!({"running_kernel": current, "installed_kernels": kernels, "note": "boot a previous kernel from the boot menu to recover"})))
            }
            "create" => Err(AdapterError::unsupported("restore points require a snapshot-capable filesystem (Btrfs); the core image uses ext4")),
            other => Err(AdapterError::unsupported(format!("recovery adapter does not implement '{}'", other))),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn system_status_reads_procfs() {
        let ctx = ExecCtx {
            uid: 0,
            home: "/".into(),
            scope: "user:0".into(),
            handles: Default::default(),
            now: 0,
            deadline: Default::default(),
            helper: None,
            resolved: Default::default(),
            approval_nonce: None,
        };
        let cmd = fcl::parse_program("system status")
            .unwrap()
            .commands
            .remove(0);
        let o = SystemAdapter.execute(&cmd, &ctx).await.unwrap();
        assert!(o.data["uptime_seconds"].is_u64());
        assert!(o.data["memory"]["total_bytes"].as_u64().unwrap() > 0);
        assert!(o.data["kernel"].is_string());
    }

    #[tokio::test]
    async fn process_list_sees_this_process_and_kill_is_scoped() {
        let me = std::process::id();
        let rows = process_table(Some(unsafe { libc::getuid() }));
        assert!(rows.iter().any(|r| r["pid"].as_i64() == Some(me as i64)));
        let ctx = ExecCtx {
            uid: unsafe { libc::getuid() },
            home: "/".into(),
            scope: "user".into(),
            handles: Default::default(),
            now: 0,
            deadline: Default::default(),
            helper: None,
            resolved: Default::default(),
            approval_nonce: None,
        };
        let pid1 = fcl::parse_program("process kill 1")
            .unwrap()
            .commands
            .remove(0);
        assert!(matches!(
            ProcessAdapter.execute(&pid1, &ctx).await,
            Err(AdapterError::Denied { .. })
        ));
        let none = fcl::parse_program("process kill 999999")
            .unwrap()
            .commands
            .remove(0);
        assert!(matches!(
            ProcessAdapter.execute(&none, &ctx).await,
            Err(AdapterError::Failed { .. })
        ));
    }

    #[tokio::test]
    async fn network_diagnostics_reports_each_stage() {
        let o = network_diagnostics().await.unwrap();
        for stage in ["link", "address", "route", "dns"] {
            assert!(o.data["stages"][stage]["ok"].is_boolean(), "{}", stage);
        }
    }

    #[tokio::test]
    async fn user_whoami_and_list() {
        let ctx = ExecCtx {
            uid: 0,
            home: "/root".into(),
            scope: "user:0".into(),
            handles: Default::default(),
            now: 0,
            deadline: Default::default(),
            helper: None,
            resolved: Default::default(),
            approval_nonce: None,
        };
        let cmd = fcl::parse_program("user whoami")
            .unwrap()
            .commands
            .remove(0);
        let o = UserAdapter.execute(&cmd, &ctx).await.unwrap();
        assert_eq!(o.data["name"], "root");
        let cmd = fcl::parse_program("user list").unwrap().commands.remove(0);
        let o = UserAdapter.execute(&cmd, &ctx).await.unwrap();
        assert!(o.data["users"]
            .as_array()
            .unwrap()
            .iter()
            .any(|u| u["name"] == "root"));
        let cmd = fcl::parse_program("user create \"bad; name\"")
            .unwrap()
            .commands
            .remove(0);
        assert!(matches!(
            UserAdapter.execute(&cmd, &ctx).await,
            Err(AdapterError::Denied { .. })
        ));
    }

    #[tokio::test]
    async fn recovery_and_diagnostics_truthful() {
        let ctx = ExecCtx {
            uid: 0,
            home: "/".into(),
            scope: "user".into(),
            handles: Default::default(),
            now: 0,
            deadline: Default::default(),
            helper: None,
            resolved: Default::default(),
            approval_nonce: None,
        };
        let cmd = fcl::parse_program("recovery create \"x\"")
            .unwrap()
            .commands
            .remove(0);
        assert!(matches!(
            RecoveryAdapter.execute(&cmd, &ctx).await,
            Err(AdapterError::Unsupported { .. })
        ));
        let cmd = fcl::parse_program("diagnostics run")
            .unwrap()
            .commands
            .remove(0);
        let o = DiagnosticsAdapter.execute(&cmd, &ctx).await.unwrap();
        assert!(o.data["root_filesystem"]["total_bytes"].is_u64());
    }
}
