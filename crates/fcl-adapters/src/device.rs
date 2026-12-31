//! Hardware-facing adapters: `device`, `network`, `storage` and `power`.
//! They enumerate sysfs/procfs and call NetworkManager (`nmcli`) where it is
//! installed. Operations a machine cannot perform (no Bluetooth radio, no
//! backlight, no removable media) are reported as unsupported, never
//! simulated (WUN-AI-004, WUN-ADM-013).

use crate::{helper::PrivilegedOp, Adapter, AdapterError, ExecCtx, Outcome};
use async_trait::async_trait;
use fcl::Command;
use serde_json::{json, Value as Json};

fn sysfs_entries(dir: &str) -> Vec<String> {
    std::fs::read_dir(dir)
        .map(|rd| {
            rd.flatten()
                .map(|e| e.file_name().to_string_lossy().to_string())
                .collect()
        })
        .unwrap_or_default()
}

pub struct DeviceAdapter;
#[async_trait]
impl Adapter for DeviceAdapter {
    fn name(&self) -> &'static str {
        "device"
    }
    async fn execute(&self, cmd: &Command, _ctx: &ExecCtx) -> Result<Outcome, AdapterError> {
        match cmd.verb.as_str() {
            "list" => {
                let devices = enumerate_devices();
                Ok(Outcome::new(
                    format!("{} device(s)", devices.len()),
                    json!({"devices": devices}),
                ))
            }
            "info" => {
                let id = cmd.arg("id").and_then(|v| v.as_str()).unwrap_or("");
                let d = enumerate_devices()
                    .into_iter()
                    .find(|d| d["id"] == id)
                    .ok_or_else(|| AdapterError::failed(format!("no supported device '{}'", id)))?;
                Ok(Outcome::new(format!("device {}", id), d))
            }
            "displays" => {
                let list = displays();
                if list.is_empty() {
                    return Err(AdapterError::unsupported(
                        "no display connector is reported by the kernel",
                    ));
                }
                Ok(Outcome::new(
                    format!("{} display(s)", list.len()),
                    json!({"displays": list}),
                ))
            }
            "audio" => {
                let cards = crate::read_trimmed("/proc/asound/cards").unwrap_or_default();
                if cards.trim().is_empty() {
                    return Err(AdapterError::unsupported("no sound cards are present"));
                }
                Ok(Outcome::new(
                    "audio devices",
                    json!({"cards": cards.lines().collect::<Vec<_>>()}),
                ))
            }
            "bluetooth_scan" => {
                let hci = sysfs_entries("/sys/class/bluetooth");
                if hci.is_empty() {
                    return Err(AdapterError::unsupported("no Bluetooth adapter is present"));
                }
                let bin = crate::first_available(&["bluetoothctl"])
                    .ok_or_else(|| AdapterError::unsupported("bluetoothctl is not installed"))?;
                let out = crate::run_fixed(&[&bin, "devices", "--paired"], None).await?;
                Ok(Outcome::new(
                    "paired Bluetooth devices",
                    json!({"adapters": hci, "devices": crate::output_text(&out)}),
                ))
            }
            "bluetooth_pair" => {
                let addr = cmd.arg("address").and_then(|v| v.as_str()).unwrap_or("");
                let ok = addr.len() == 17
                    && addr.chars().enumerate().all(|(i, c)| {
                        if i % 3 == 2 {
                            c == ':'
                        } else {
                            c.is_ascii_hexdigit()
                        }
                    });
                if !ok {
                    return Err(AdapterError::denied("address must be AA:BB:CC:DD:EE:FF"));
                }
                let bin = crate::first_available(&["bluetoothctl"])
                    .ok_or_else(|| AdapterError::unsupported("bluetoothctl is not installed"))?;
                let out = crate::run_fixed(&[&bin, "pair", addr], None).await?;
                if out.status.success() {
                    Ok(Outcome::new(
                        format!("paired with {}", addr),
                        json!({"address": addr}),
                    ))
                } else {
                    Err(AdapterError::failed(crate::output_text(&out)))
                }
            }
            "usb" => {
                let mut devs = Vec::new();
                for d in sysfs_entries("/sys/bus/usb/devices") {
                    if !d.starts_with("usb") && !d.contains(':') {
                        continue;
                    }
                    devs.push(json!({"bus": d, "vendor": crate::read_trimmed(&format!("/sys/bus/usb/devices/{}/idVendor", d)), "product_id": crate::read_trimmed(&format!("/sys/bus/usb/devices/{}/idProduct", d)), "product": crate::read_trimmed(&format!("/sys/bus/usb/devices/{}/product", d))}));
                }
                Ok(Outcome::new(
                    format!("{} USB device(s)", devs.len()),
                    json!({"devices": devs}),
                ))
            }
            other => Err(AdapterError::unsupported(format!(
                "device adapter does not implement '{}'",
                other
            ))),
        }
    }
}

pub fn displays() -> Vec<Json> {
    let mut list = Vec::new();
    for c in sysfs_entries("/sys/class/drm") {
        if !c.starts_with("card") || c.contains("-") {
            continue;
        }
        let status = crate::read_trimmed(&format!("/sys/class/drm/{}/status", c));
        let enabled = crate::read_trimmed(&format!("/sys/class/drm/{}/enabled", c));
        if status.as_deref() == Some("disconnected") {
            continue;
        }
        let modes = crate::read_trimmed(&format!("/sys/class/drm/{}/modes", c))
            .map(|m| m.lines().take(8).map(str::to_string).collect::<Vec<_>>())
            .unwrap_or_default();
        list.push(json!({"id": c, "status": status, "enabled": enabled, "modes": modes}));
    }
    list
}

fn enumerate_devices() -> Vec<Json> {
    let mut d = Vec::new();
    for n in sysfs_entries("/sys/class/net") {
        d.push(json!({"id": format!("net:{}", n), "class": "network", "driver": crate::read_trimmed(&format!("/sys/class/net/{}/device/driver", n)).map(|_| readlink_name(&format!("/sys/class/net/{}/device/driver", n))).unwrap_or_default(), "mac": crate::read_trimmed(&format!("/sys/class/net/{}/address", n)), "carrier": crate::read_trimmed(&format!("/sys/class/net/{}/carrier", n))}));
    }
    for c in sysfs_entries("/sys/class/drm") {
        if c.starts_with("card") && !c.contains('-') {
            d.push(json!({"id": format!("display:{}", c), "class": "display", "status": crate::read_trimmed(&format!("/sys/class/drm/{}/status", c))}));
        }
    }
    for b in sysfs_entries("/sys/class/backlight") {
        d.push(json!({"id": format!("backlight:{}", b), "class": "backlight", "brightness": crate::read_trimmed(&format!("/sys/class/backlight/{}/brightness", b)), "max": crate::read_trimmed(&format!("/sys/class/backlight/{}/max_brightness", b))}));
    }
    for p in sysfs_entries("/sys/class/power_supply") {
        d.push(json!({"id": format!("power:{}", p), "class": "power_supply", "type": crate::read_trimmed(&format!("/sys/class/power_supply/{}/type", p)), "capacity": crate::read_trimmed(&format!("/sys/class/power_supply/{}/capacity", p)), "status": crate::read_trimmed(&format!("/sys/class/power_supply/{}/status", p))}));
    }
    for h in sysfs_entries("/sys/class/bluetooth") {
        d.push(json!({"id": format!("bluetooth:{}", h), "class": "bluetooth"}));
    }
    if let Ok(rd) = std::fs::read_dir("/sys/class/block") {
        for b in rd.flatten() {
            let n = b.file_name().to_string_lossy().to_string();
            if n.starts_with("loop") || n.starts_with("ram") {
                continue;
            }
            d.push(json!({"id": format!("block:{}", n), "class": "storage", "removable": crate::read_trimmed(&format!("/sys/class/block/{}/removable", n)), "size_sectors": crate::read_trimmed(&format!("/sys/class/block/{}/size", n))}));
        }
    }
    d
}

fn readlink_name(p: &str) -> String {
    std::fs::read_link(p)
        .map(|l| {
            l.file_name()
                .map(|s| s.to_string_lossy().to_string())
                .unwrap_or_default()
        })
        .unwrap_or_default()
}

// ------------------------------- network ----------------------------------

async fn nmcli(args: &[&str]) -> Result<std::process::Output, AdapterError> {
    let bin = crate::first_available(&["nmcli"])
        .ok_or_else(|| AdapterError::unsupported("NetworkManager (nmcli) is not installed"))?;
    let mut full = vec![bin.as_str(), "-t"];
    full.extend_from_slice(args);
    crate::run_fixed(&full, None).await
}

fn valid_ssid(s: &str) -> bool {
    !s.is_empty() && s.len() <= 32 && !s.chars().any(|c| c.is_control())
}

pub struct NetworkAdapter;
#[async_trait]
impl Adapter for NetworkAdapter {
    fn name(&self) -> &'static str {
        "network"
    }
    async fn execute(&self, cmd: &Command, ctx: &ExecCtx) -> Result<Outcome, AdapterError> {
        match cmd.verb.as_str() {
            "status" => {
                let out = nmcli(&["-f", "GENERAL.DEVICE,GENERAL.STATE,GENERAL.CONNECTION,IP4.ADDRESS,IP4.GATEWAY,IP4.DNS", "device", "show"]).await;
                match out {
                    Ok(o) if o.status.success() => Ok(Outcome::new(
                        "network status",
                        json!({"manager": "NetworkManager", "devices": crate::output_text(&o)}),
                    )),
                    _ => {
                        // Fallback when NetworkManager is absent: kernel view only.
                        let mut ifs = Vec::new();
                        for n in sysfs_entries("/sys/class/net") {
                            ifs.push(json!({"name": n, "state": crate::read_trimmed(&format!("/sys/class/net/{}/operstate", n)), "addresses": crate::read_trimmed(&format!("/sys/class/net/{}/address", n))}));
                        }
                        Ok(Outcome::new(
                            "network status (kernel view; NetworkManager not available)",
                            json!({"manager": "none", "interfaces": ifs}),
                        ))
                    }
                }
            }
            "list" => {
                let o =
                    nmcli(&["-f", "NAME,TYPE,DEVICE", "connection", "show", "--active"]).await?;
                let conns: Vec<Json> = String::from_utf8_lossy(&o.stdout)
                    .lines()
                    .filter_map(|l| {
                        let f: Vec<&str> = l.split(':').collect();
                        Some(json!({"name": f.first()?, "type": f.get(1)?, "device": f.get(2)?}))
                    })
                    .collect();
                Ok(Outcome::new(
                    format!("{} active connection(s)", conns.len()),
                    json!({"connections": conns}),
                ))
            }
            "wifi_scan" => {
                let o = nmcli(&[
                    "-f",
                    "IN-USE,SSID,SECURITY,SIGNAL",
                    "device",
                    "wifi",
                    "list",
                    "--rescan",
                    "no",
                ])
                .await?;
                let nets: Vec<Json> = String::from_utf8_lossy(&o.stdout).lines().filter_map(|l| {
                    let f: Vec<&str> = l.split(':').collect();
                    Some(json!({"in_use": *f.first()? == "*", "ssid": f.get(1)?, "security": f.get(2)?, "signal": f.get(3)?.parse::<i64>().ok()}))
                }).collect();
                Ok(Outcome::new(
                    format!("{} Wi-Fi network(s) visible", nets.len()),
                    json!({"networks": nets}),
                ))
            }
            "connect" => {
                let ssid = cmd
                    .arg("ssid")
                    .and_then(|v| match v {
                        fcl::Value::Str(s) => Some(s.clone()),
                        _ => None,
                    })
                    .ok_or_else(|| AdapterError::denied("ssid must be a quoted string"))?;
                if !valid_ssid(&ssid) {
                    return Err(AdapterError::denied("invalid SSID"));
                }
                let o = nmcli(&["device", "wifi", "connect", &ssid]).await?;
                if o.status.success() {
                    Ok(Outcome::new(
                        format!("connected to {}", ssid),
                        json!({"ssid": ssid}),
                    ))
                } else {
                    let text = crate::output_text(&o);
                    if text.contains("Secrets were required")
                        || text.to_lowercase().contains("password")
                    {
                        Err(AdapterError::failed("this network requires a password; enter it through the system Wi-Fi prompt so it stays in the OS secret store"))
                    } else {
                        Err(AdapterError::failed(text))
                    }
                }
            }
            "disconnect" => {
                let o = nmcli(&[
                    "-t",
                    "-f",
                    "GENERAL.DEVICE,GENERAL.STATE",
                    "device",
                    "status",
                ])
                .await?;
                let dev = String::from_utf8_lossy(&o.stdout)
                    .lines()
                    .find(|l| l.contains(":connected"))
                    .and_then(|l| l.split(':').next().map(str::to_string))
                    .ok_or_else(|| AdapterError::failed("no connected device"))?;
                let o = nmcli(&["device", "disconnect", &dev]).await?;
                if o.status.success() {
                    Ok(Outcome::new(
                        format!("disconnected {}", dev),
                        json!({"device": dev}),
                    ))
                } else {
                    Err(AdapterError::failed(crate::output_text(&o)))
                }
            }
            "vpn_list" => {
                let o = nmcli(&["-f", "NAME,TYPE", "connection", "show"]).await?;
                let vpns: Vec<String> = String::from_utf8_lossy(&o.stdout)
                    .lines()
                    .filter(|l| l.contains(":vpn"))
                    .map(|l| l.split(':').next().unwrap_or("").to_string())
                    .collect();
                Ok(Outcome::new(
                    format!("{} VPN connection(s) configured", vpns.len()),
                    json!({"vpns": vpns}),
                ))
            }
            "vpn_connect" => {
                let name = cmd.arg("name").and_then(|v| v.as_str()).unwrap_or("");
                if name.is_empty() || name.len() > 64 || name.starts_with('-') {
                    return Err(AdapterError::denied("invalid connection name"));
                }
                let _ = ctx;
                let o = nmcli(&["connection", "up", name]).await?;
                if o.status.success() {
                    Ok(Outcome::new(
                        format!("VPN {} active", name),
                        json!({"vpn": name}),
                    ))
                } else {
                    Err(AdapterError::failed(crate::output_text(&o)))
                }
            }
            other => Err(AdapterError::unsupported(format!(
                "network adapter does not implement '{}'",
                other
            ))),
        }
    }
}

// ------------------------------- storage ----------------------------------

pub struct StorageAdapter;
#[async_trait]
impl Adapter for StorageAdapter {
    fn name(&self) -> &'static str {
        "storage"
    }
    async fn execute(&self, cmd: &Command, ctx: &ExecCtx) -> Result<Outcome, AdapterError> {
        let device = |n: &str| -> Result<String, AdapterError> {
            let d = cmd
                .arg(n)
                .and_then(|v| v.as_str())
                .unwrap_or("")
                .to_string();
            if crate::helper::valid_device(&d) {
                Ok(d)
            } else {
                Err(AdapterError::denied(
                    "device must be a /dev/sdX, /dev/vdX, /dev/nvmeXnY or /dev/mmcblkX path",
                ))
            }
        };
        match cmd.verb.as_str() {
            "list" => {
                let mut parts = Vec::new();
                if let Ok(s) = std::fs::read_to_string("/proc/partitions") {
                    for l in s.lines().skip(2) {
                        let f: Vec<&str> = l.split_whitespace().collect();
                        if f.len() == 4 {
                            parts.push(json!({"device": format!("/dev/{}", f[3]), "size_bytes": f[2].parse::<u64>().unwrap_or(0) * 1024}));
                        }
                    }
                }
                let mounts: Vec<Json> = std::fs::read_to_string("/proc/mounts").map(|s| s.lines().filter_map(|l| {
                    let f: Vec<&str> = l.split_whitespace().collect();
                    (f.len() >= 4 && !f[1].starts_with("/snap") && !f[0].starts_with("cgroup") && f[0] != "none" && f[2] != "proc" && f[2] != "sysfs" && f[2] != "devpts" && f[2] != "tmpfs" && f[2] != "mqueue" && f[2] != "debugfs" && f[2] != "tracefs" && f[2] != "securityfs" && f[2] != "pstore" && f[2] != "bpf" && f[2] != "hugetlbfs" && f[2] != "configfs" && f[2] != "fusectl" && f[2] != "binfmt_misc" && f[2] != "autofs" && f[2] != "rpc_pipefs" && f[2] != "nsfs" && f[2] != "efivarfs")
                        .then(|| json!({"device": f[0], "mountpoint": f[1], "fstype": f[2], "options": f[3]}))
                }).collect()).unwrap_or_default();
                let usage: Vec<Json> = mounts
                    .iter()
                    .filter_map(|m| m["mountpoint"].as_str().map(super::system::disk_usage))
                    .collect();
                Ok(Outcome::new(
                    format!("{} partition(s), {} mount(s)", parts.len(), mounts.len()),
                    json!({"partitions": parts, "mounts": mounts, "usage": usage}),
                ))
            }
            "info" => {
                let d = device("device")?;
                let name = d.trim_start_matches("/dev/");
                let sectors: u64 = crate::read_trimmed(&format!("/sys/class/block/{}/size", name))
                    .and_then(|s| s.parse().ok())
                    .unwrap_or(0);
                if sectors == 0 {
                    return Err(AdapterError::failed(format!(
                        "{} is not a present block device",
                        d
                    )));
                }
                Ok(Outcome::new(
                    format!("device {}", d),
                    json!({"device": d, "size_bytes": sectors * 512, "removable": crate::read_trimmed(&format!("/sys/class/block/{}/removable", name)), "read_only": crate::read_trimmed(&format!("/sys/class/block/{}/ro", name))}),
                ))
            }
            "mount" => {
                let d = device("device")?;
                let mp = cmd.arg("mountpoint").and_then(|v| v.as_str()).unwrap_or("");
                if !crate::helper::valid_mountpoint(mp) {
                    return Err(AdapterError::denied(
                        "mountpoint must be under /media or /mnt",
                    ));
                }
                let helper = ctx.helper.clone().ok_or_else(|| {
                    AdapterError::unsupported("no OS authorization helper is available")
                })?;
                let text = helper
                    .exec(
                        &PrivilegedOp::Mount {
                            device: d.clone(),
                            mountpoint: mp.to_string(),
                            fstype: "auto".into(),
                        },
                        "storage",
                    )
                    .await?;
                Ok(Outcome::new(
                    format!("mounted {} at {}", d, mp),
                    json!({"device": d, "mountpoint": mp, "detail": text}),
                ))
            }
            "unmount" | "eject" => {
                let d = device("device")?;
                let helper = ctx.helper.clone().ok_or_else(|| {
                    AdapterError::unsupported("no OS authorization helper is available")
                })?;
                let text = helper
                    .exec(&PrivilegedOp::Umount(d.clone()), "storage")
                    .await?;
                Ok(Outcome::new(
                    format!("unmounted {}", d),
                    json!({"device": d, "detail": text}),
                ))
            }
            "format" => {
                let d = device("device")?;
                let fs = cmd.arg("fstype").and_then(|v| v.as_str()).unwrap_or("");
                if !["ext4", "vfat", "exfat"].contains(&fs) {
                    return Err(AdapterError::denied("unsupported filesystem type"));
                }
                let helper = ctx.helper.clone().ok_or_else(|| {
                    AdapterError::unsupported("no OS authorization helper is available")
                })?;
                let text = helper
                    .exec(
                        &PrivilegedOp::Format {
                            device: d.clone(),
                            fstype: fs.to_string(),
                        },
                        "storage",
                    )
                    .await?;
                Ok(Outcome::new(
                    format!("formatted {} as {}", d, fs),
                    json!({"device": d, "fstype": fs, "detail": text}),
                ))
            }
            other => Err(AdapterError::unsupported(format!(
                "storage adapter does not implement '{}'",
                other
            ))),
        }
    }
}

// -------------------------------- power -----------------------------------

pub struct PowerAdapter;
#[async_trait]
impl Adapter for PowerAdapter {
    fn name(&self) -> &'static str {
        "power"
    }
    async fn execute(&self, cmd: &Command, ctx: &ExecCtx) -> Result<Outcome, AdapterError> {
        match cmd.verb.as_str() {
            "status" => {
                let supplies: Vec<Json> = sysfs_entries("/sys/class/power_supply").iter().map(|p| json!({"name": p, "type": crate::read_trimmed(&format!("/sys/class/power_supply/{}/type", p)), "capacity": crate::read_trimmed(&format!("/sys/class/power_supply/{}/capacity", p)), "status": crate::read_trimmed(&format!("/sys/class/power_supply/{}/status", p))})).collect();
                let sleep_states = crate::read_trimmed("/sys/power/state").unwrap_or_default();
                let backlights = sysfs_entries("/sys/class/backlight");
                Ok(Outcome::new(
                    "power status",
                    json!({"supplies": supplies, "on_battery": supplies.iter().any(|s| s["status"] == "Discharging"), "sleep_states": sleep_states.split_whitespace().collect::<Vec<_>>(), "backlights": backlights, "lid_switch": std::path::Path::new("/proc/acpi/button/lid").exists()}),
                ))
            }
            "suspend" | "hibernate" | "reboot" | "shutdown" => {
                let helper = ctx.helper.clone().ok_or_else(|| {
                    AdapterError::unsupported("no OS authorization helper is available")
                })?;
                let op = match cmd.verb.as_str() {
                    "suspend" => PrivilegedOp::Suspend,
                    "hibernate" => PrivilegedOp::Hibernate,
                    "reboot" => PrivilegedOp::Reboot,
                    _ => PrivilegedOp::Poweroff,
                };
                if matches!(op, PrivilegedOp::Suspend | PrivilegedOp::Hibernate) {
                    let states = crate::read_trimmed("/sys/power/state").unwrap_or_default();
                    let want = if matches!(op, PrivilegedOp::Suspend) {
                        "mem"
                    } else {
                        "disk"
                    };
                    if !states.split_whitespace().any(|s| s == want) {
                        return Err(AdapterError::unsupported(format!(
                            "this machine does not support '{}' sleep",
                            want
                        )));
                    }
                }
                let text = helper.exec(&op, ctx.approval_for_helper()?).await?;
                Ok(Outcome::new(
                    format!("{} requested", cmd.verb),
                    json!({"action": cmd.verb, "detail": text}),
                ))
            }
            "brightness_get" => {
                let d = sysfs_entries("/sys/class/backlight")
                    .into_iter()
                    .next()
                    .ok_or_else(|| {
                        AdapterError::unsupported("this system has no controllable backlight")
                    })?;
                let max =
                    crate::read_trimmed(&format!("/sys/class/backlight/{}/max_brightness", d))
                        .and_then(|s| s.parse::<i64>().ok())
                        .unwrap_or(1);
                let cur = crate::read_trimmed(&format!("/sys/class/backlight/{}/brightness", d))
                    .and_then(|s| s.parse::<i64>().ok())
                    .unwrap_or(0);
                Ok(Outcome::new(
                    format!("brightness {}%", cur * 100 / max.max(1)),
                    json!({"device": d, "percent": cur * 100 / max.max(1)}),
                ))
            }
            "brightness_set" => {
                let pct = cmd
                    .arg("percent")
                    .and_then(|v| match v {
                        fcl::Value::Int(i) => Some(*i),
                        _ => None,
                    })
                    .ok_or_else(|| AdapterError::denied("percent must be an integer"))?
                    as u8;
                let d = sysfs_entries("/sys/class/backlight")
                    .into_iter()
                    .next()
                    .ok_or_else(|| {
                        AdapterError::unsupported("this system has no controllable backlight")
                    })?;
                let helper = ctx.helper.clone().ok_or_else(|| {
                    AdapterError::unsupported("no OS authorization helper is available")
                })?;
                helper
                    .exec(
                        &PrivilegedOp::Brightness {
                            device: d.clone(),
                            percent: pct,
                        },
                        "power",
                    )
                    .await?;
                Ok(Outcome::new(
                    format!("brightness set to {}%", pct),
                    json!({"device": d, "percent": pct}),
                ))
            }
            "profile_set" => {
                if crate::first_available(&["powerprofilesctl"]).is_none() {
                    return Err(AdapterError::unsupported(
                        "power-profiles-daemon is not installed",
                    ));
                }
                let p = cmd.arg("profile").and_then(|v| v.as_str()).unwrap_or("");
                let out = crate::run_fixed(&["powerprofilesctl", "set", p], None).await?;
                if out.status.success() {
                    Ok(Outcome::new(
                        format!("power profile {}", p),
                        json!({"profile": p}),
                    ))
                } else {
                    Err(AdapterError::failed(crate::output_text(&out)))
                }
            }
            other => Err(AdapterError::unsupported(format!(
                "power adapter does not implement '{}'",
                other
            ))),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use fcl::parse_program;

    fn ctx() -> ExecCtx {
        ExecCtx {
            uid: unsafe { libc::getuid() },
            home: "/".into(),
            scope: "user".into(),
            handles: Default::default(),
            now: 0,
            deadline: Default::default(),
            helper: Some(std::sync::Arc::new(crate::helper::MockHelper::new(true))),
            resolved: Default::default(),
            approval_nonce: None,
        }
    }
    fn cmd(s: &str) -> Command {
        parse_program(s).unwrap().commands.remove(0)
    }

    #[tokio::test]
    async fn device_list_and_storage_list_read_kernel_state() {
        let o = DeviceAdapter
            .execute(&cmd("device list"), &ctx())
            .await
            .unwrap();
        assert!(o.data["devices"]
            .as_array()
            .unwrap()
            .iter()
            .any(|d| d["id"] == "net:lo"));
        let o = StorageAdapter
            .execute(&cmd("storage list"), &ctx())
            .await
            .unwrap();
        assert!(o.data["mounts"]
            .as_array()
            .unwrap()
            .iter()
            .any(|m| m["mountpoint"] == "/"));
    }

    #[tokio::test]
    async fn unsupported_hardware_is_reported_not_simulated() {
        let o = PowerAdapter
            .execute(&cmd("power brightness_set 50"), &ctx())
            .await;
        // Host test machines have no backlight; the VM does not either.
        assert!(matches!(o, Err(AdapterError::Unsupported { .. })));
        let o = DeviceAdapter
            .execute(&cmd("device bluetooth_pair AA:BB:CC:DD:EE:FF"), &ctx())
            .await;
        assert!(matches!(o, Err(AdapterError::Unsupported { .. })));
        let o = DeviceAdapter
            .execute(&cmd("device bluetooth_pair not-an-address"), &ctx())
            .await;
        assert!(matches!(o, Err(AdapterError::Denied { .. })));
    }

    #[tokio::test]
    async fn storage_operations_validate_devices() {
        for bad in [
            "storage format /dev/sda;reboot ext4",
            "storage format /dev ext4",
            "storage mount /dev/sdb /etc",
        ] {
            let p = parse_program(bad).unwrap();
            assert!(
                StorageAdapter
                    .execute(&p.commands[0], &ctx())
                    .await
                    .is_err(),
                "{}",
                bad
            );
        }
        let o = StorageAdapter
            .execute(&cmd("storage info /dev/sdz9"), &ctx())
            .await;
        assert!(matches!(o, Err(AdapterError::Failed { .. })));
        assert!(parse_program("storage format /dev/sdb ntfs").is_err()); // rejected by the type checker
    }

    #[tokio::test]
    async fn network_connect_validates_ssid_and_never_handles_secrets() {
        let o = NetworkAdapter
            .execute(&cmd("network connect \"my\\u{1}ssid\""), &ctx())
            .await;
        assert!(matches!(o, Err(AdapterError::Denied { .. })));
        assert!(valid_ssid("Home"));
        assert!(!valid_ssid(""));
    }

    #[tokio::test]
    async fn power_status_reports_sleep_states() {
        let o = PowerAdapter
            .execute(&cmd("power status"), &ctx())
            .await
            .unwrap();
        assert!(o.data["sleep_states"].is_array());
    }
}
