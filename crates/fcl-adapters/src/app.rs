//! Application adapter: discovers installed `.desktop` entries and launches
//! them by name. Only registered applications can be opened — there is no
//! "run arbitrary command" operation. Package installation goes through the
//! privileged helper with a validated package name.

use crate::{helper::PrivilegedOp, Adapter, AdapterError, ExecCtx, Outcome};
use async_trait::async_trait;
use fcl::Command;
use serde_json::{json, Value as Json};
use std::collections::HashMap;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DesktopEntry {
    pub id: String,
    pub name: String,
    pub exec: String,
    pub terminal: bool,
    pub categories: Vec<String>,
    pub no_display: bool,
}

/// Minimal, spec-compliant `.desktop` key reader (Name, Exec, Terminal,
/// NoDisplay, Categories, Hidden). Never executes anything.
pub fn parse_desktop(text: &str, id: &str) -> Option<DesktopEntry> {
    let mut name = None;
    let mut exec = None;
    let mut terminal = false;
    let mut no_display = false;
    let mut hidden = false;
    let mut categories = vec![];
    let mut in_main = true;
    for line in text.lines() {
        let l = line.trim();
        if l.starts_with('[') {
            in_main = l == "[Desktop Entry]";
            continue;
        }
        if !in_main {
            continue;
        }
        if let Some((k, v)) = l.split_once('=') {
            match k.trim() {
                "Name" => name = Some(v.trim().to_string()),
                "Exec" => exec = Some(v.trim().to_string()),
                "Terminal" => terminal = v.trim() == "true",
                "NoDisplay" => no_display = v.trim() == "true",
                "Hidden" => hidden = v.trim() == "true",
                "Categories" => {
                    categories = v
                        .split(';')
                        .filter(|s| !s.is_empty())
                        .map(str::to_string)
                        .collect()
                }
                _ => {}
            }
        }
    }
    if hidden || exec.is_none() {
        return None;
    }
    Some(DesktopEntry {
        id: id.to_string(),
        name: name.unwrap_or_else(|| id.to_string()),
        exec: exec.unwrap(),
        terminal,
        categories,
        no_display,
    })
}

/// Split an Exec key into argv per the Desktop Entry spec (quotes, escapes,
/// reserved `%%`), dropping field codes (%f %F %u %U %i %c %k) since FCL
/// passes no file arguments.
pub fn exec_argv(exec: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut cur = String::new();
    let mut chars = exec.chars().peekable();
    let mut in_quote: Option<char> = None;
    while let Some(c) = chars.next() {
        match (in_quote, c) {
            (Some(q), q2) if q == q2 => in_quote = None,
            (Some(_), _) => cur.push(c),
            (None, '"' | '\'') => in_quote = Some(c),
            (None, '\\') => {
                if let Some(n) = chars.next() {
                    cur.push(n);
                }
            }
            (None, c) if c.is_whitespace() => {
                if !cur.is_empty() {
                    out.push(std::mem::take(&mut cur));
                }
            }
            (None, '%') => match chars.peek() {
                Some('%') => {
                    chars.next();
                    cur.push('%');
                }
                Some('f') | Some('F') | Some('u') | Some('U') | Some('i') | Some('c')
                | Some('k') | Some('d') | Some('D') | Some('n') | Some('N') | Some('v') => {
                    chars.next();
                }
                _ => cur.push('%'),
            },
            (None, c) => cur.push(c),
        }
    }
    if !cur.is_empty() {
        out.push(cur);
    }
    out
}

pub fn discover(home: &std::path::Path) -> Vec<DesktopEntry> {
    let mut entries: HashMap<String, DesktopEntry> = HashMap::new();
    let dirs = [
        std::path::PathBuf::from("/usr/share/applications"),
        std::path::PathBuf::from("/usr/local/share/applications"),
        home.join(".local/share/applications"),
    ];
    for d in dirs {
        let Ok(rd) = std::fs::read_dir(&d) else {
            continue;
        };
        for e in rd.flatten() {
            let p = e.path();
            if p.extension().and_then(|x| x.to_str()) != Some("desktop") {
                continue;
            }
            let id = e.file_name().to_string_lossy().replace(".desktop", "");
            if let Some(entry) = std::fs::read_to_string(&p)
                .ok()
                .and_then(|t| parse_desktop(&t, &id))
            {
                entries.insert(entry.id.clone(), entry);
            }
        }
    }
    let mut v: Vec<DesktopEntry> = entries.into_values().collect();
    v.sort_by_key(|a| a.name.to_lowercase());
    v
}

pub struct AppAdapter {
    spawned: std::sync::Mutex<HashMap<String, Vec<u32>>>,
}

impl AppAdapter {
    pub fn new() -> Self {
        Self {
            spawned: std::sync::Mutex::new(HashMap::new()),
        }
    }
    fn find<'a>(entries: &'a [DesktopEntry], name: &str) -> Option<&'a DesktopEntry> {
        let n = name.to_lowercase();
        entries
            .iter()
            .find(|e| e.name.to_lowercase() == n || e.id.to_lowercase() == n)
            .or_else(|| entries.iter().find(|e| e.name.to_lowercase().contains(&n)))
    }
}
impl Default for AppAdapter {
    fn default() -> Self {
        Self::new()
    }
}

#[async_trait]
impl Adapter for AppAdapter {
    fn name(&self) -> &'static str {
        "app"
    }
    async fn execute(&self, cmd: &Command, ctx: &ExecCtx) -> Result<Outcome, AdapterError> {
        let entries = discover(&ctx.home);
        match cmd.verb.as_str() {
            "list" => {
                let visible: Vec<Json> = entries.iter().filter(|e| !e.no_display).map(|e| json!({"id": e.id, "name": e.name, "terminal": e.terminal, "categories": e.categories})).collect();
                Ok(Outcome::new(
                    format!("{} installed application(s)", visible.len()),
                    json!({"apps": visible}),
                ))
            }
            "search" => {
                let q = cmd
                    .arg("query")
                    .and_then(|v| v.as_str())
                    .unwrap_or("")
                    .to_lowercase();
                let hits: Vec<Json> = entries
                    .iter()
                    .filter(|e| {
                        e.name.to_lowercase().contains(&q)
                            || e.categories.iter().any(|c| c.to_lowercase().contains(&q))
                    })
                    .map(|e| json!({"id": e.id, "name": e.name}))
                    .collect();
                Ok(Outcome::new(
                    format!("{} match(es)", hits.len()),
                    json!({"apps": hits}),
                ))
            }
            "open" => {
                let name = cmd.arg("name").and_then(|v| v.as_str()).unwrap_or("");
                let entry = Self::find(&entries, name).ok_or_else(|| {
                    AdapterError::unsupported(format!(
                        "no installed application matches '{}'",
                        name
                    ))
                })?;
                if entry.terminal {
                    return Err(AdapterError::unsupported("this application needs a terminal; open one from the human desktop (the AI does not run interactive shells)"));
                }
                let argv = exec_argv(&entry.exec);
                if argv.is_empty() || argv[0].contains('/') && !argv[0].starts_with("/usr/") {
                    return Err(AdapterError::denied("application Exec is not permitted"));
                }
                let bin = if argv[0].contains('/') {
                    argv[0].clone()
                } else {
                    crate::first_available(&[&argv[0]]).ok_or_else(|| {
                        AdapterError::unsupported(format!("{} is not installed", argv[0]))
                    })?
                };
                let child = tokio::process::Command::new(&bin)
                    .args(&argv[1..])
                    .current_dir(&ctx.home)
                    .env("HOME", &ctx.home)
                    .env_remove("LD_PRELOAD")
                    .stdin(std::process::Stdio::null())
                    .stdout(std::process::Stdio::null())
                    .stderr(std::process::Stdio::null())
                    .spawn();
                match child {
                    Ok(mut c) => {
                        let pid = c.id().unwrap_or(0);
                        tokio::spawn(async move {
                            let _ = c.wait().await;
                        });
                        self.spawned
                            .lock()
                            .unwrap()
                            .entry(entry.id.clone())
                            .or_default()
                            .push(pid);
                        Ok(Outcome::new(
                            format!("opened {}", entry.name),
                            json!({"id": entry.id, "name": entry.name, "pid": pid}),
                        ))
                    }
                    Err(e) => Err(AdapterError::failed(format!(
                        "{} could not start: {}",
                        entry.name, e
                    ))),
                }
            }
            "close" => {
                let name = cmd.arg("name").and_then(|v| v.as_str()).unwrap_or("");
                let entry = Self::find(&entries, name).ok_or_else(|| {
                    AdapterError::unsupported(format!(
                        "no installed application matches '{}'",
                        name
                    ))
                })?;
                let pids = self
                    .spawned
                    .lock()
                    .unwrap()
                    .remove(&entry.id)
                    .unwrap_or_default();
                if pids.is_empty() {
                    return Err(AdapterError::unsupported(format!(
                        "{} has no window opened through the AI assistant",
                        entry.name
                    )));
                }
                for pid in pids {
                    unsafe {
                        libc::kill(pid as libc::pid_t, libc::SIGTERM);
                    }
                }
                Ok(Outcome::new(
                    format!("closed {}", entry.name),
                    json!({"id": entry.id}),
                ))
            }
            "install" | "uninstall" => {
                let pkg = cmd.arg("id").and_then(|v| v.as_str()).unwrap_or("");
                if !crate::helper::valid_package_name(pkg) {
                    return Err(AdapterError::denied(
                        "package id must be a valid APT package name",
                    ));
                }
                let helper = ctx.helper.clone().ok_or_else(|| {
                    AdapterError::unsupported("no OS authorization helper is available")
                })?;
                let op = if cmd.verb == "install" {
                    PrivilegedOp::AptInstall(pkg.to_string())
                } else {
                    PrivilegedOp::AptRemove(pkg.to_string())
                };
                let text = helper.exec(&op, ctx.approval_for_helper()?).await?;
                Ok(Outcome::new(
                    format!("{} {}", cmd.verb, pkg),
                    json!({"package": pkg, "source": "ubuntu (APT)", "detail": text}),
                ))
            }
            other => Err(AdapterError::unsupported(format!(
                "app adapter does not implement '{}'",
                other
            ))),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_desktop_entries_and_never_keeps_hidden_ones() {
        let e = parse_desktop("[Desktop Entry]\nType=Application\nName=Text Editor\nExec=editor %F\nTerminal=false\nCategories=Utility;TextEditor;\n", "editor").unwrap();
        assert_eq!(e.name, "Text Editor");
        assert!(e.categories.contains(&"TextEditor".to_string()));
        assert!(parse_desktop("[Desktop Entry]\nHidden=true\nExec=x\n", "x").is_none());
        assert!(parse_desktop("[Other Group]\nExec=x\n", "x").is_none());
    }

    #[test]
    fn exec_splitting_follows_desktop_entry_rules() {
        assert_eq!(exec_argv("firefox %u"), vec!["firefox"]);
        assert_eq!(
            exec_argv("/usr/bin/foo --file \"%HOME/x y.txt\" %%"),
            vec!["/usr/bin/foo", "--file", "%HOME/x y.txt", "%"]
        );
        assert_eq!(
            exec_argv("env FOO=1 /opt/app"),
            vec!["env", "FOO=1", "/opt/app"]
        );
    }

    #[tokio::test]
    async fn open_reports_unknown_apps_truthfully() {
        let home = std::env::temp_dir().join(format!("fcl-app-{}", std::process::id()));
        std::fs::create_dir_all(&home).unwrap();
        let ctx = ExecCtx {
            uid: unsafe { libc::getuid() },
            home: home.clone(),
            scope: "user".into(),
            handles: Default::default(),
            now: 0,
            deadline: Default::default(),
            helper: Some(std::sync::Arc::new(crate::helper::MockHelper::new(true))),
            resolved: Default::default(),
            approval_nonce: None,
        };
        let a = AppAdapter::new();
        let cmd = fcl::parse_program("app open \"Definitely Not Installed 12345\"")
            .unwrap()
            .commands
            .remove(0);
        assert!(matches!(
            a.execute(&cmd, &ctx).await,
            Err(AdapterError::Unsupported { .. })
        ));
        let cmd = fcl::parse_program("app install \"bad;pkg\"")
            .unwrap()
            .commands
            .remove(0);
        assert!(matches!(
            a.execute(&cmd, &ctx).await,
            Err(AdapterError::Denied { .. })
        ));
        let cmd = fcl::parse_program("app list").unwrap().commands.remove(0);
        assert!(a.execute(&cmd, &ctx).await.is_ok());
    }
}
