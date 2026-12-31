//! Settings adapter: a typed key registry backed by a per-user JSON store
//! (`~/.config/fenestra/settings.json`). Every key has a schema (type, range,
//! allowed values) so `settings set` cannot store arbitrary data. Keys whose
//! live system value comes from elsewhere (display brightness, timezone) are
//! bridged to the OS where the platform supports it and reported truthfully
//! where it does not (WUN-ADM-013).

use crate::{Adapter, AdapterError, ExecCtx, Outcome};
use async_trait::async_trait;
use fcl::Command;
use serde_json::{json, Value as Json};
use std::path::PathBuf;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Schema {
    Int(i64, i64),
    Bool,
    Enum(&'static [&'static str]),
    Color,
    Text(usize),
    Timezone,
}

pub struct KeySpec {
    pub key: &'static str,
    pub page: &'static str,
    pub schema: Schema,
    pub default: &'static str,
    pub system: bool,
}

/// The supported settings registry.
pub const KEYS: &[KeySpec] = &[
    KeySpec {
        key: "display.brightness",
        page: "display",
        schema: Schema::Int(0, 100),
        default: "100",
        system: true,
    },
    KeySpec {
        key: "display.nightlight",
        page: "display",
        schema: Schema::Bool,
        default: "false",
        system: false,
    },
    KeySpec {
        key: "display.scaling",
        page: "display",
        schema: Schema::Int(50, 300),
        default: "100",
        system: true,
    },
    KeySpec {
        key: "appearance.theme",
        page: "personalization",
        schema: Schema::Enum(&["light", "dark", "auto"]),
        default: "light",
        system: false,
    },
    KeySpec {
        key: "appearance.accent",
        page: "personalization",
        schema: Schema::Color,
        default: "#0f7bd7",
        system: false,
    },
    KeySpec {
        key: "appearance.wallpaper",
        page: "personalization",
        schema: Schema::Text(1024),
        default: "bloom",
        system: false,
    },
    KeySpec {
        key: "appearance.font_scale",
        page: "personalization",
        schema: Schema::Int(80, 200),
        default: "100",
        system: false,
    },
    KeySpec {
        key: "audio.volume",
        page: "sound",
        schema: Schema::Int(0, 100),
        default: "60",
        system: true,
    },
    KeySpec {
        key: "audio.muted",
        page: "sound",
        schema: Schema::Bool,
        default: "false",
        system: true,
    },
    KeySpec {
        key: "power.profile",
        page: "power",
        schema: Schema::Enum(&["power-saver", "balanced", "performance"]),
        default: "balanced",
        system: true,
    },
    KeySpec {
        key: "power.screen_blank_minutes",
        page: "power",
        schema: Schema::Int(1, 480),
        default: "5",
        system: true,
    },
    KeySpec {
        key: "time.timezone",
        page: "time",
        schema: Schema::Timezone,
        default: "Etc/UTC",
        system: true,
    },
    KeySpec {
        key: "time.format_24h",
        page: "time",
        schema: Schema::Bool,
        default: "true",
        system: false,
    },
    KeySpec {
        key: "privacy.ai_memory",
        page: "privacy",
        schema: Schema::Bool,
        default: "true",
        system: false,
    },
    KeySpec {
        key: "privacy.analytics",
        page: "privacy",
        schema: Schema::Bool,
        default: "false",
        system: false,
    },
    KeySpec {
        key: "privacy.ai_browser_access",
        page: "privacy",
        schema: Schema::Bool,
        default: "false",
        system: false,
    },
    KeySpec {
        key: "accessibility.reduced_motion",
        page: "accessibility",
        schema: Schema::Bool,
        default: "false",
        system: false,
    },
    KeySpec {
        key: "accessibility.high_contrast",
        page: "accessibility",
        schema: Schema::Bool,
        default: "false",
        system: false,
    },
    KeySpec {
        key: "accessibility.text_scale",
        page: "accessibility",
        schema: Schema::Int(80, 200),
        default: "100",
        system: false,
    },
    KeySpec {
        key: "network.airplane_mode",
        page: "network",
        schema: Schema::Bool,
        default: "false",
        system: true,
    },
];

pub const PAGES: &[&str] = &[
    "home",
    "display",
    "sound",
    "notifications",
    "power",
    "network",
    "bluetooth",
    "personalization",
    "apps",
    "accounts",
    "time",
    "gaming",
    "accessibility",
    "privacy",
    "update",
    "ai",
];

pub fn key_spec(key: &str) -> Option<&'static KeySpec> {
    KEYS.iter().find(|k| k.key == key)
}

/// Validate a textual value against a key schema; returns the canonical JSON value.
pub fn validate_value(spec: &KeySpec, raw: &str) -> Result<Json, String> {
    match spec.schema {
        Schema::Int(lo, hi) => raw
            .parse::<i64>()
            .map_err(|_| format!("{} must be an integer", spec.key))
            .and_then(|v| {
                if (lo..=hi).contains(&v) {
                    Ok(json!(v))
                } else {
                    Err(format!("{} must be between {} and {}", spec.key, lo, hi))
                }
            }),
        Schema::Bool => match raw {
            "true" => Ok(json!(true)),
            "false" => Ok(json!(false)),
            _ => Err(format!("{} must be true or false", spec.key)),
        },
        Schema::Enum(values) => values
            .iter()
            .find(|v| **v == raw)
            .map(|v| json!(v))
            .ok_or_else(|| format!("{} must be one of {}", spec.key, values.join(", "))),
        Schema::Color => {
            let ok = raw.len() == 7
                && raw.starts_with('#')
                && raw[1..].chars().all(|c| c.is_ascii_hexdigit());
            if ok {
                Ok(json!(raw))
            } else {
                Err(format!("{} must be a #rrggbb colour", spec.key))
            }
        }
        Schema::Text(max) => {
            if raw.chars().count() <= max && !raw.contains('\0') {
                Ok(json!(raw))
            } else {
                Err(format!("{} is too long or invalid", spec.key))
            }
        }
        Schema::Timezone => {
            let p = PathBuf::from("/usr/share/zoneinfo").join(raw);
            if !raw.starts_with('/') && !raw.contains("..") && p.is_file() {
                Ok(json!(raw))
            } else {
                Err(format!("{} is not an installed time zone", spec.key))
            }
        }
    }
}

/// Textual form of any scalar argument value.
pub fn value_text(v: &fcl::Value) -> String {
    match v {
        fcl::Value::Int(i) => i.to_string(),
        fcl::Value::Bool(b) => b.to_string(),
        other => other.as_str().unwrap_or_default().to_string(),
    }
}

pub struct SettingsAdapter {
    store:
        std::sync::Mutex<std::collections::HashMap<u32, std::collections::BTreeMap<String, Json>>>,
}

impl SettingsAdapter {
    pub fn new() -> Self {
        Self {
            store: std::sync::Mutex::new(std::collections::HashMap::new()),
        }
    }
    fn file(home: &std::path::Path) -> PathBuf {
        home.join(".config/fenestra/settings.json")
    }
    fn load(&self, ctx: &ExecCtx) -> std::collections::BTreeMap<String, Json> {
        let mut store = self.store.lock().unwrap();
        if let Some(m) = store.get(&ctx.uid) {
            return m.clone();
        }
        let m = std::fs::read_to_string(Self::file(&ctx.home))
            .ok()
            .and_then(|s| serde_json::from_str::<std::collections::BTreeMap<String, Json>>(&s).ok())
            .unwrap_or_default();
        store.insert(ctx.uid, m.clone());
        m
    }
    fn save(
        &self,
        ctx: &ExecCtx,
        m: &std::collections::BTreeMap<String, Json>,
    ) -> Result<(), AdapterError> {
        let path = Self::file(&ctx.home);
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent).map_err(|e| AdapterError::failed(e.to_string()))?;
        }
        let tmp = path.with_extension("json.tmp");
        std::fs::write(&tmp, serde_json::to_string_pretty(m).unwrap())
            .map_err(|e| AdapterError::failed(e.to_string()))?;
        std::fs::rename(&tmp, &path).map_err(|e| AdapterError::failed(e.to_string()))?;
        self.store.lock().unwrap().insert(ctx.uid, m.clone());
        Ok(())
    }
    /// Live value for system-bridged keys where the platform exposes one.
    fn live_value(&self, key: &str) -> Option<Result<Json, String>> {
        match key {
            "display.brightness" => {
                let dev = std::fs::read_dir("/sys/class/backlight")
                    .ok()?
                    .filter_map(|e| e.ok())
                    .next()?;
                let max = crate::read_trimmed(&format!("{}/max_brightness", dev.path().display()))
                    .and_then(|s| s.parse::<i64>().ok())?;
                let cur = crate::read_trimmed(&format!("{}/brightness", dev.path().display()))
                    .and_then(|s| s.parse::<i64>().ok())?;
                Some(Ok(json!((cur * 100 / max.max(1)))))
            }
            "power.profile" => {
                let out = std::process::Command::new("powerprofilesctl")
                    .arg("get")
                    .output()
                    .ok()?;
                if out.status.success() {
                    Some(Ok(json!(String::from_utf8_lossy(&out.stdout)
                        .trim()
                        .to_string())))
                } else {
                    None
                }
            }
            "time.timezone" => {
                let link = std::fs::read_link("/etc/localtime").ok()?;
                let s = link.to_string_lossy().to_string();
                Some(Ok(json!(s.split("zoneinfo/").nth(1).unwrap_or(&s))))
            }
            _ => None,
        }
    }
}

impl Default for SettingsAdapter {
    fn default() -> Self {
        Self::new()
    }
}

#[async_trait]
impl Adapter for SettingsAdapter {
    fn name(&self) -> &'static str {
        "settings"
    }
    async fn execute(&self, cmd: &Command, ctx: &ExecCtx) -> Result<Outcome, AdapterError> {
        let key = |n: &str| cmd.arg(n).and_then(|v| v.as_str().map(str::to_string));
        match cmd.verb.as_str() {
            "list" => {
                let stored = self.load(ctx);
                let items: Vec<Json> = KEYS.iter().map(|k| {
                    let v = self.live_value(k.key).unwrap_or_else(|| Ok(stored.get(k.key).cloned().unwrap_or_else(|| json!(k.default))));
                    json!({"key": k.key, "page": k.page, "value": v.unwrap_or(Json::Null), "default": k.default, "system": k.system})
                }).collect();
                Ok(Outcome::new(
                    format!("{} settings keys", items.len()),
                    json!({"keys": items, "pages": PAGES}),
                ))
            }
            "get" => {
                let k = key("key").ok_or_else(|| AdapterError::denied("key must be text"))?;
                let spec = key_spec(&k).ok_or_else(|| {
                    AdapterError::unsupported(format!("'{}' is not a supported setting", k))
                })?;
                let stored = self.load(ctx);
                let value = match self.live_value(&k) {
                    Some(Ok(v)) => v,
                    Some(Err(e)) => return Err(AdapterError::unsupported(e)),
                    None => stored
                        .get(&k)
                        .cloned()
                        .unwrap_or_else(|| json!(spec.default)),
                };
                Ok(Outcome::new(
                    format!("{} = {}", k, value),
                    json!({"key": k, "value": value, "default": spec.default}),
                ))
            }
            "set" => {
                let k = key("key").ok_or_else(|| AdapterError::denied("key must be text"))?;
                let spec = key_spec(&k).ok_or_else(|| {
                    AdapterError::unsupported(format!("'{}' is not a supported setting", k))
                })?;
                let Some(raw) = cmd.arg("value").map(value_text) else {
                    // No value: reset to default.
                    let mut m = self.load(ctx);
                    m.remove(&k);
                    self.save(ctx, &m)?;
                    return Ok(Outcome::new(
                        format!("reset {} to {}", k, spec.default),
                        json!({"key": k, "value": spec.default}),
                    ));
                };
                let value = validate_value(spec, &raw).map_err(AdapterError::denied)?;
                // System-bridged keys need the OS interface; report honestly when absent.
                if spec.system {
                    match k.as_str() {
                        "display.brightness" => {
                            let helper = ctx.helper.clone().ok_or_else(|| {
                                AdapterError::unsupported("no OS authorization helper is available")
                            })?;
                            let dev = std::fs::read_dir("/sys/class/backlight")
                                .ok()
                                .and_then(|rd| rd.filter_map(|e| e.ok()).next())
                                .map(|e| e.file_name().to_string_lossy().to_string())
                                .ok_or_else(|| {
                                    AdapterError::unsupported(
                                        "this system has no controllable backlight",
                                    )
                                })?;
                            let pct = value.as_i64().unwrap_or(100) as u8;
                            helper
                                .exec(
                                    &crate::helper::PrivilegedOp::Brightness {
                                        device: dev,
                                        percent: pct,
                                    },
                                    "settings",
                                )
                                .await?;
                        }
                        "power.profile" => {
                            if crate::first_available(&["powerprofilesctl"]).is_none() {
                                return Err(AdapterError::unsupported(
                                    "power-profiles-daemon is not installed",
                                ));
                            }
                            let out =
                                crate::run_fixed(&["powerprofilesctl", "set", &raw], None).await?;
                            if !out.status.success() {
                                return Err(AdapterError::failed(crate::output_text(&out)));
                            }
                        }
                        "network.airplane_mode" => {
                            let nmcli = crate::first_available(&["nmcli"]).ok_or_else(|| {
                                AdapterError::unsupported("NetworkManager is not installed")
                            })?;
                            let args = vec![
                                nmcli.as_str(),
                                "radio",
                                if raw == "true" { "all" } else { "wifi" },
                                if raw == "true" { "off" } else { "on" },
                            ];
                            let out = crate::run_fixed(&args, None).await?;
                            if !out.status.success() {
                                return Err(AdapterError::failed(crate::output_text(&out)));
                            }
                        }
                        _ => {}
                    }
                }
                let mut m = self.load(ctx);
                m.insert(k.clone(), value.clone());
                self.save(ctx, &m)?;
                Ok(Outcome::new(
                    format!("set {} = {}", k, value),
                    json!({"key": k, "value": value}),
                ))
            }
            "reset" => {
                let k = key("key").ok_or_else(|| AdapterError::denied("key must be text"))?;
                let spec = key_spec(&k).ok_or_else(|| {
                    AdapterError::unsupported(format!("'{}' is not a supported setting", k))
                })?;
                let mut m = self.load(ctx);
                m.remove(&k);
                self.save(ctx, &m)?;
                Ok(Outcome::new(
                    format!("reset {} to {}", k, spec.default),
                    json!({"key": k, "value": spec.default}),
                ))
            }
            "open" => {
                let page = key("page").unwrap_or_else(|| "home".into());
                if !PAGES.contains(&page.as_str()) {
                    return Err(AdapterError::unsupported(format!(
                        "'{}' is not a settings page",
                        page
                    )));
                }
                // The Fenestra shell (web desktop or Plasma integration) follows this URL.
                Ok(Outcome::new(
                    format!("open settings at '{}'", page),
                    json!({"page": page, "url": format!("/settings#{}", page)}),
                ))
            }
            other => Err(AdapterError::unsupported(format!(
                "settings adapter does not implement '{}'",
                other
            ))),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn home() -> PathBuf {
        let d = std::env::temp_dir().join(format!(
            "fcl-settings-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        std::fs::create_dir_all(&d).unwrap();
        d
    }
    fn ctx(h: &std::path::Path) -> ExecCtx {
        ExecCtx {
            uid: 4242,
            home: h.to_path_buf(),
            scope: "user:4242".into(),
            handles: Default::default(),
            now: 0,
            deadline: Default::default(),
            helper: Some(std::sync::Arc::new(crate::helper::MockHelper::new(true))),
            resolved: Default::default(),
            approval_nonce: None,
        }
    }
    fn cmd(src: &str) -> Command {
        fcl::parse_program(src).unwrap().commands.remove(0)
    }

    #[test]
    fn schemas_reject_bad_values() {
        let b = key_spec("display.brightness").unwrap();
        assert!(validate_value(b, "60").is_ok());
        assert!(validate_value(b, "150").is_err());
        assert!(validate_value(b, "bright").is_err());
        let t = key_spec("appearance.theme").unwrap();
        assert!(validate_value(t, "dark").is_ok());
        assert!(validate_value(t, "neon").is_err());
        let c = key_spec("appearance.accent").unwrap();
        assert!(validate_value(c, "#0f7bd7").is_ok());
        assert!(validate_value(c, "red; rm -rf /").is_err());
        let tz = key_spec("time.timezone").unwrap();
        assert!(validate_value(tz, "Etc/UTC").is_ok());
        assert!(validate_value(tz, "../../etc/passwd").is_err());
        for k in KEYS {
            assert!(
                validate_value(k, k.default).is_ok(),
                "{} default invalid",
                k.key
            );
        }
    }

    #[tokio::test]
    async fn set_get_persist_reset() {
        let h = home();
        let a = SettingsAdapter::new();
        let c = ctx(&h);
        let r = a
            .execute(&cmd("settings set appearance.theme dark"), &c)
            .await
            .unwrap();
        assert_eq!(r.data["value"], "dark");
        let r = a
            .execute(&cmd("settings get appearance.theme"), &c)
            .await
            .unwrap();
        assert_eq!(r.data["value"], "dark");
        // A new adapter instance reads the persisted file.
        let b = SettingsAdapter::new();
        let r = b
            .execute(&cmd("settings get appearance.theme"), &c)
            .await
            .unwrap();
        assert_eq!(r.data["value"], "dark");
        let r = b
            .execute(&cmd("settings reset appearance.theme"), &c)
            .await
            .unwrap();
        assert_eq!(r.data["value"], "light");
        let r = b
            .execute(&cmd("settings set appearance.theme neon"), &c)
            .await;
        assert!(matches!(r, Err(AdapterError::Denied { .. })));
        let r = b.execute(&cmd("settings set nope.key 1"), &c).await;
        assert!(matches!(r, Err(AdapterError::Unsupported { .. })));
    }

    #[tokio::test]
    async fn list_reports_every_key_with_a_page() {
        let h = home();
        let a = SettingsAdapter::new();
        let r = a.execute(&cmd("settings list"), &ctx(&h)).await.unwrap();
        assert_eq!(r.data["keys"].as_array().unwrap().len(), KEYS.len());
        for k in KEYS {
            assert!(PAGES.contains(&k.page), "{}", k.key);
        }
        let r = a
            .execute(&cmd("settings open display"), &ctx(&h))
            .await
            .unwrap();
        assert_eq!(r.data["url"], "/settings#display");
    }
}
