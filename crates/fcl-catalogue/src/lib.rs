//! Versioned capability catalogue for the Fenestra Command Language (FCL).
//!
//! Every FCL operation must be registered here before it can be parsed into a
//! typed command or executed. The catalogue is the single source of truth for
//! argument schemas, risk tiers (WUN-AI-014), required capability scopes,
//! data-flow effects (WUN-AI-016) and the adapter that implements the command.
//! It is intentionally plain data so that [`Catalogue::validate`] can prove
//! structural invariants (unique ids, risk consistent with effects, every
//! scope named, every command owned by an adapter).

use serde::{Deserialize, Serialize};
use std::sync::LazyLock;

pub const CATALOGUE_VERSION: u32 = 1;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Domain {
    App,
    Browser,
    System,
    Process,
    Service,
    User,
    Window,
    Device,
    Network,
    Storage,
    Power,
    Settings,
    File,
    Update,
    Recovery,
    Diagnostics,
}

impl Domain {
    pub const ALL: &'static [Domain] = &[
        Domain::App,
        Domain::Browser,
        Domain::System,
        Domain::Process,
        Domain::Service,
        Domain::User,
        Domain::Window,
        Domain::Device,
        Domain::Network,
        Domain::Storage,
        Domain::Power,
        Domain::Settings,
        Domain::File,
        Domain::Update,
        Domain::Recovery,
        Domain::Diagnostics,
    ];
    pub fn as_str(self) -> &'static str {
        match self {
            Domain::App => "app",
            Domain::Browser => "browser",
            Domain::System => "system",
            Domain::Process => "process",
            Domain::Service => "service",
            Domain::User => "user",
            Domain::Window => "window",
            Domain::Device => "device",
            Domain::Network => "network",
            Domain::Storage => "storage",
            Domain::Power => "power",
            Domain::Settings => "settings",
            Domain::File => "file",
            Domain::Update => "update",
            Domain::Recovery => "recovery",
            Domain::Diagnostics => "diagnostics",
        }
    }
    pub fn parse(s: &str) -> Option<Domain> {
        Domain::ALL.iter().copied().find(|d| d.as_str() == s)
    }
}

/// Risk tiers from the AI control-plane specification §5.5.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub enum Risk {
    /// Read-only within an active user grant.
    R0,
    /// Reversible; may run under a bounded user-configured grant.
    R1,
    /// Persistent or external; preview and fresh explicit approval.
    R2,
    /// Privileged or destructive; approval plus OS authorization.
    R3,
}

impl Risk {
    pub fn label(self) -> &'static str {
        match self {
            Risk::R0 => "observe",
            Risk::R1 => "reversible",
            Risk::R2 => "persistent/external",
            Risk::R3 => "privileged/destructive",
        }
    }
}

/// What a command does to user data or the outside world. Used to render the
/// data-flow preview required by WUN-AI-016 and to cross-check risk tiers.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Effect {
    Read,
    Open,
    Navigate,
    /// Activates a page control; may have external side effects.
    Activate,
    /// Closes a window or ends a session; unsaved work may be lost.
    Close,
    Write,
    Install,
    Uninstall,
    Upload,
    Download,
    Submit,
    Send,
    Delete,
    Publish,
    Share,
    Privileged,
    Security,
    Account,
    Firmware,
}

impl Effect {
    pub fn label(self) -> &'static str {
        match self {
            Effect::Read => "reads data",
            Effect::Open => "opens an application or file",
            Effect::Navigate => "navigates to a location or page",
            Effect::Activate => "activates a page control (may have external effects)",
            Effect::Close => "closes a window or session; unsaved work may be lost",
            Effect::Write => "changes files or settings",
            Effect::Install => "installs software",
            Effect::Uninstall => "removes software",
            Effect::Upload => "uploads data to a service",
            Effect::Download => "downloads data",
            Effect::Submit => "submits a form or transaction",
            Effect::Send => "sends a communication",
            Effect::Delete => "deletes data",
            Effect::Publish => "publishes content",
            Effect::Share => "shares data",
            Effect::Privileged => "requires administrator authorization",
            Effect::Security => "changes security settings",
            Effect::Account => "changes accounts",
            Effect::Firmware => "changes firmware or boot trust",
        }
    }
}

/// Kinds of short-lived typed references (`@name`) that commands may produce.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum RefKind {
    Element,
    Page,
    Tab,
    Window,
    Form,
    Item,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum ArgType {
    /// A single bare word or a quoted string (app names, ids).
    Text,
    /// Must be a quoted string. Used wherever free content is supplied so that
    /// stray tokens can never be mistaken for content.
    String,
    /// Filesystem path token (may contain `/`, `~`, `.`, `-`, `_`); validated
    /// by the file adapter against the user's resource scope.
    Path,
    /// `@name` reference of the given kind, produced by an earlier command.
    Ref(RefKind),
    /// Integer within inclusive bounds.
    Int { min: i64, max: i64 },
    /// `true` / `false`.
    Bool,
    /// One of a fixed set of identifiers.
    Enum(Vec<String>),
    /// URL (validated scheme http/https).
    Url,
    /// Any scalar (quoted string, number, boolean or bare word). The adapter
    /// validates it against the target key's schema.
    Value,
}

impl ArgType {
    /// Human-readable type name for documentation and API surfaces. serde_json
    /// cannot represent a tagged newtype variant that holds a sequence
    /// (`Enum(Vec<String>)`), so JSON views of the catalogue use this label.
    pub fn type_label(&self) -> String {
        match self {
            ArgType::Text => "text".into(),
            ArgType::String => "string".into(),
            ArgType::Path => "path".into(),
            ArgType::Ref(k) => format!("@ref:{:?}", k).to_lowercase(),
            ArgType::Int { min, max } => format!("int({min}..{max})"),
            ArgType::Bool => "bool".into(),
            ArgType::Enum(opts) => format!("enum({})", opts.join("|")),
            ArgType::Url => "url".into(),
            ArgType::Value => "value".into(),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ArgSpec {
    pub name: &'static str,
    pub ty: ArgType,
    #[serde(default)]
    pub optional: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CommandSpec {
    /// Stable identifier `<domain>.<verb>`, e.g. `file.copy`.
    pub id: &'static str,
    pub domain: Domain,
    pub verb: &'static str,
    pub args: Vec<ArgSpec>,
    pub risk: Risk,
    /// Capability scopes required; the broker checks each against user grants.
    pub scopes: Vec<String>,
    pub effects: Vec<Effect>,
    /// Adapter id that implements this command.
    pub adapter: &'static str,
    /// Reference kind produced, if any.
    pub produces: Option<RefKind>,
    pub version: u32,
    pub summary: &'static str,
}

impl CommandSpec {
    pub fn required_args(&self) -> usize {
        self.args.iter().filter(|a| !a.optional).count()
    }
    pub fn positional_count(&self, given: usize) -> bool {
        given >= self.required_args() && given <= self.args.len()
    }
}

macro_rules! e {
    ($($x:expr),* $(,)?) => { vec![$($x),*] };
}

#[allow(clippy::too_many_arguments)] // one field per catalogue column; this is declarative data
fn spec(
    id: &'static str,
    domain: Domain,
    verb: &'static str,
    args: Vec<ArgSpec>,
    risk: Risk,
    scopes: &'static [&'static str],
    effects: Vec<Effect>,
    adapter: &'static str,
    produces: Option<RefKind>,
    summary: &'static str,
) -> CommandSpec {
    CommandSpec {
        id,
        domain,
        verb,
        args,
        risk,
        scopes: scopes.iter().map(|s| s.to_string()).collect(),
        effects,
        adapter,
        produces,
        version: CATALOGUE_VERSION,
        summary,
    }
}

fn text(name: &'static str) -> ArgSpec {
    ArgSpec {
        name,
        ty: ArgType::Text,
        optional: false,
    }
}
fn string(name: &'static str) -> ArgSpec {
    ArgSpec {
        name,
        ty: ArgType::String,
        optional: false,
    }
}
fn path(name: &'static str) -> ArgSpec {
    ArgSpec {
        name,
        ty: ArgType::Path,
        optional: false,
    }
}
fn r#ref(name: &'static str, kind: RefKind) -> ArgSpec {
    ArgSpec {
        name,
        ty: ArgType::Ref(kind),
        optional: false,
    }
}
fn int(name: &'static str, min: i64, max: i64) -> ArgSpec {
    ArgSpec {
        name,
        ty: ArgType::Int { min, max },
        optional: false,
    }
}
fn opt(name: &'static str, ty: ArgType) -> ArgSpec {
    ArgSpec {
        name,
        ty,
        optional: true,
    }
}
fn r#enum(name: &'static str, values: &'static [&'static str]) -> ArgSpec {
    ArgSpec {
        name,
        ty: ArgType::Enum(values.iter().map(|s| s.to_string()).collect()),
        optional: false,
    }
}
fn url(name: &'static str) -> ArgSpec {
    ArgSpec {
        name,
        ty: ArgType::Url,
        optional: false,
    }
}

/// Effects that only a destructive/privileged (R3) command may declare.
const R3_ONLY: &[Effect] = &[
    Effect::Privileged,
    Effect::Firmware,
    Effect::Account,
    Effect::Uninstall,
    Effect::Security,
];
/// Effects that require at least R2.
const R2_MIN: &[Effect] = &[
    Effect::Activate,
    Effect::Close,
    Effect::Write,
    Effect::Install,
    Effect::Uninstall,
    Effect::Upload,
    Effect::Download,
    Effect::Submit,
    Effect::Send,
    Effect::Delete,
    Effect::Publish,
    Effect::Share,
    Effect::Privileged,
    Effect::Security,
    Effect::Account,
    Effect::Firmware,
];

pub fn catalogue() -> &'static [CommandSpec] {
    &CATALOGUE
}

pub struct Catalogue;

impl Catalogue {
    pub fn version() -> u32 {
        CATALOGUE_VERSION
    }
    pub fn all() -> &'static [CommandSpec] {
        &CATALOGUE
    }
    pub fn get(domain: Domain, verb: &str) -> Option<&'static CommandSpec> {
        CATALOGUE
            .iter()
            .find(|c| c.domain == domain && c.verb == verb)
    }
    pub fn by_id(id: &str) -> Option<&'static CommandSpec> {
        CATALOGUE.iter().find(|c| c.id == id)
    }
    pub fn domains() -> impl Iterator<Item = Domain> {
        Domain::ALL.iter().copied()
    }

    /// Structural invariants the catalogue must satisfy (WUN-AI-002/014/028).
    pub fn validate() -> Vec<String> {
        let mut problems = Vec::new();
        let mut seen = std::collections::HashSet::new();
        for c in CATALOGUE.iter() {
            if !seen.insert(c.id) {
                problems.push(format!("duplicate command id {}", c.id));
            }
            let expect = format!("{}.{}", c.domain.as_str(), c.verb);
            if c.id != expect {
                problems.push(format!(
                    "{}: id does not match domain.verb ({})",
                    c.id, expect
                ));
            }
            if c.version != CATALOGUE_VERSION {
                problems.push(format!("{}: stale version", c.id));
            }
            if c.scopes.is_empty() {
                problems.push(format!("{}: no capability scope declared", c.id));
            }
            if c.adapter.is_empty() {
                problems.push(format!("{}: no adapter", c.id));
            }
            if c.risk == Risk::R0 && c.effects.iter().any(|e| *e != Effect::Read) {
                problems.push(format!("{}: R0 command declares a non-read effect", c.id));
            }
            if c.risk < Risk::R3 && c.effects.iter().any(|e| R3_ONLY.contains(e)) {
                problems.push(format!("{}: destructive/privileged effect below R3", c.id));
            }
            if c.risk < Risk::R2 && c.effects.iter().any(|e| R2_MIN.contains(e)) {
                problems.push(format!("{}: persistent/external effect below R2", c.id));
            }
            if c.risk == Risk::R2 && !c.effects.iter().any(|e| R2_MIN.contains(e)) {
                problems.push(format!(
                    "{}: R2 command declares no persistent/external effect",
                    c.id
                ));
            }
            if c.risk == Risk::R1 && c.effects.iter().any(|e| R2_MIN.contains(e)) {
                problems.push(format!("{}: R1 command declares a persistent effect", c.id));
            }
            // Optional arguments must trail required ones.
            let mut seen_opt = false;
            for a in &c.args {
                if a.optional {
                    seen_opt = true;
                } else if seen_opt {
                    problems.push(format!("{}: required argument after optional", c.id));
                }
            }
            if c.produces.is_some() && !c.scopes.iter().any(|s| s.starts_with("browser")) {
                // Non-browser commands may produce refs too; nothing to check.
            }
        }
        problems
    }

    /// Capability-to-command trace (WUN-AI-028): domain -> commands.
    pub fn trace() -> Vec<(Domain, Vec<&'static str>)> {
        Domain::ALL
            .iter()
            .map(|d| {
                (
                    *d,
                    CATALOGUE
                        .iter()
                        .filter(|c| c.domain == *d)
                        .map(|c| c.id)
                        .collect(),
                )
            })
            .collect()
    }
}

static CATALOGUE: LazyLock<Vec<CommandSpec>> = LazyLock::new(|| {
    vec![
        // ---------------- app ----------------
        spec(
            "app.list",
            Domain::App,
            "list",
            e![],
            Risk::R0,
            &["app:read"],
            e![Effect::Read],
            "app",
            None,
            "List installed applications",
        ),
        spec(
            "app.search",
            Domain::App,
            "search",
            e![text("query")],
            Risk::R0,
            &["app:read"],
            e![Effect::Read],
            "app",
            None,
            "Search the application catalogue",
        ),
        spec(
            "app.open",
            Domain::App,
            "open",
            e![text("name")],
            Risk::R1,
            &["app:launch"],
            e![Effect::Open],
            "app",
            None,
            "Open an installed application by name",
        ),
        spec(
            "app.close",
            Domain::App,
            "close",
            e![text("name")],
            Risk::R1,
            &["app:launch"],
            e![Effect::Open],
            "app",
            None,
            "Close an application's windows",
        ),
        spec(
            "app.install",
            Domain::App,
            "install",
            e![string("id")],
            Risk::R2,
            &["app:install"],
            e![Effect::Install],
            "package",
            None,
            "Install an application from an authorized source",
        ),
        spec(
            "app.uninstall",
            Domain::App,
            "uninstall",
            e![string("id")],
            Risk::R3,
            &["app:install"],
            e![Effect::Uninstall, Effect::Delete],
            "package",
            None,
            "Remove an installed application",
        ),
        // ---------------- browser ----------------
        spec(
            "browser.profiles",
            Domain::Browser,
            "profiles",
            e![],
            Risk::R0,
            &["browser:read"],
            e![Effect::Read],
            "browser",
            None,
            "List browser profiles the user has authorized",
        ),
        spec(
            "browser.select",
            Domain::Browser,
            "select",
            e![text("profile")],
            Risk::R1,
            &["browser:session"],
            e![Effect::Open],
            "browser",
            None,
            "Select the authorized browser profile for subsequent commands",
        ),
        spec(
            "browser.windows",
            Domain::Browser,
            "windows",
            e![],
            Risk::R0,
            &["browser:read"],
            e![Effect::Read],
            "browser",
            None,
            "List browser windows",
        ),
        spec(
            "browser.window_new",
            Domain::Browser,
            "window_new",
            e![],
            Risk::R1,
            &["browser:session"],
            e![Effect::Open],
            "browser",
            Some(RefKind::Window),
            "Open a new browser window",
        ),
        spec(
            "browser.window_close",
            Domain::Browser,
            "window_close",
            e![r#ref("window", RefKind::Window)],
            Risk::R1,
            &["browser:session"],
            e![Effect::Open],
            "browser",
            None,
            "Close a browser window",
        ),
        spec(
            "browser.tabs",
            Domain::Browser,
            "tabs",
            e![],
            Risk::R0,
            &["browser:read"],
            e![Effect::Read],
            "browser",
            None,
            "List tabs in the selected profile",
        ),
        spec(
            "browser.tab_new",
            Domain::Browser,
            "tab_new",
            e![opt("url", ArgType::Url)],
            Risk::R1,
            &["browser:session"],
            e![Effect::Open, Effect::Navigate],
            "browser",
            Some(RefKind::Tab),
            "Open a new tab, optionally at a URL",
        ),
        spec(
            "browser.tab_select",
            Domain::Browser,
            "tab_select",
            e![r#ref("tab", RefKind::Tab)],
            Risk::R1,
            &["browser:session"],
            e![Effect::Open],
            "browser",
            None,
            "Make a tab current",
        ),
        spec(
            "browser.tab_close",
            Domain::Browser,
            "tab_close",
            e![r#ref("tab", RefKind::Tab)],
            Risk::R1,
            &["browser:session"],
            e![Effect::Open],
            "browser",
            None,
            "Close a tab",
        ),
        spec(
            "browser.navigate",
            Domain::Browser,
            "navigate",
            e![url("url")],
            Risk::R1,
            &["browser:navigate"],
            e![Effect::Navigate, Effect::Read],
            "browser",
            Some(RefKind::Page),
            "Navigate the current tab to a URL",
        ),
        spec(
            "browser.back",
            Domain::Browser,
            "back",
            e![],
            Risk::R1,
            &["browser:navigate"],
            e![Effect::Navigate],
            "browser",
            None,
            "Go back in history",
        ),
        spec(
            "browser.forward",
            Domain::Browser,
            "forward",
            e![],
            Risk::R1,
            &["browser:navigate"],
            e![Effect::Navigate],
            "browser",
            None,
            "Go forward in history",
        ),
        spec(
            "browser.reload",
            Domain::Browser,
            "reload",
            e![],
            Risk::R1,
            &["browser:navigate"],
            e![Effect::Navigate],
            "browser",
            None,
            "Reload the current page",
        ),
        spec(
            "browser.search",
            Domain::Browser,
            "search",
            e![string("query")],
            Risk::R1,
            &["browser:navigate"],
            e![Effect::Navigate, Effect::Read],
            "browser",
            Some(RefKind::Page),
            "Search the web from the selected profile",
        ),
        spec(
            "browser.read",
            Domain::Browser,
            "read",
            e![],
            Risk::R0,
            &["browser:read"],
            e![Effect::Read],
            "browser",
            Some(RefKind::Page),
            "Read the current page's text and controls",
        ),
        spec(
            "browser.find",
            Domain::Browser,
            "find",
            e![string("text")],
            Risk::R0,
            &["browser:read"],
            e![Effect::Read],
            "browser",
            Some(RefKind::Element),
            "Locate a page control by accessible name or text",
        ),
        spec(
            "browser.click",
            Domain::Browser,
            "click",
            e![r#ref("element", RefKind::Element)],
            Risk::R2,
            &["browser:interact"],
            e![Effect::Activate, Effect::Read],
            "browser",
            None,
            "Activate a located page control",
        ),
        spec(
            "browser.fill",
            Domain::Browser,
            "fill",
            e![r#ref("element", RefKind::Element), string("value")],
            Risk::R1,
            &["browser:interact"],
            e![Effect::Open],
            "browser",
            None,
            "Enter text into a located form field without submitting",
        ),
        spec(
            "browser.review",
            Domain::Browser,
            "review",
            e![],
            Risk::R0,
            &["browser:read"],
            e![Effect::Read],
            "browser",
            Some(RefKind::Form),
            "Preview exactly what the current form would submit",
        ),
        spec(
            "browser.submit",
            Domain::Browser,
            "submit",
            e![r#ref("form", RefKind::Form)],
            Risk::R2,
            &["browser:submit"],
            e![Effect::Submit, Effect::Send],
            "browser",
            None,
            "Submit the reviewed form",
        ),
        spec(
            "browser.bookmarks",
            Domain::Browser,
            "bookmarks",
            e![],
            Risk::R0,
            &["browser:read"],
            e![Effect::Read],
            "browser",
            None,
            "List bookmarks",
        ),
        spec(
            "browser.bookmark_add",
            Domain::Browser,
            "bookmark_add",
            e![url("url"), string("title")],
            Risk::R2,
            &["browser:write"],
            e![Effect::Write],
            "browser",
            None,
            "Add a bookmark",
        ),
        spec(
            "browser.bookmark_remove",
            Domain::Browser,
            "bookmark_remove",
            e![url("url")],
            Risk::R2,
            &["browser:write"],
            e![Effect::Delete],
            "browser",
            None,
            "Remove a bookmark",
        ),
        spec(
            "browser.history",
            Domain::Browser,
            "history",
            e![],
            Risk::R0,
            &["browser:read"],
            e![Effect::Read],
            "browser",
            None,
            "List recent history entries",
        ),
        spec(
            "browser.history_clear",
            Domain::Browser,
            "history_clear",
            e![],
            Risk::R2,
            &["browser:write"],
            e![Effect::Delete],
            "browser",
            None,
            "Clear browsing history",
        ),
        spec(
            "browser.downloads",
            Domain::Browser,
            "downloads",
            e![],
            Risk::R0,
            &["browser:read"],
            e![Effect::Read],
            "browser",
            None,
            "List downloads",
        ),
        spec(
            "browser.download",
            Domain::Browser,
            "download",
            e![url("url"), path("dest")],
            Risk::R2,
            &["browser:download", "file:write"],
            e![Effect::Download, Effect::Write],
            "browser",
            None,
            "Download a URL to a file",
        ),
        spec(
            "browser.upload",
            Domain::Browser,
            "upload",
            e![r#ref("element", RefKind::Element), path("file")],
            Risk::R2,
            &["browser:upload", "file:read"],
            e![Effect::Upload, Effect::Read],
            "browser",
            None,
            "Upload a local file to a located file input",
        ),
        spec(
            "browser.settings_get",
            Domain::Browser,
            "settings_get",
            e![text("key")],
            Risk::R0,
            &["browser:read"],
            e![Effect::Read],
            "browser",
            None,
            "Read a browser setting",
        ),
        spec(
            "browser.settings_set",
            Domain::Browser,
            "settings_set",
            e![text("key"), string("value")],
            Risk::R2,
            &["browser:write"],
            e![Effect::Write],
            "browser",
            None,
            "Change a browser setting",
        ),
        spec(
            "browser.extensions",
            Domain::Browser,
            "extensions",
            e![],
            Risk::R0,
            &["browser:read"],
            e![Effect::Read],
            "browser",
            None,
            "List installed extensions",
        ),
        spec(
            "browser.extension_install",
            Domain::Browser,
            "extension_install",
            e![string("id")],
            Risk::R2,
            &["browser:write"],
            e![Effect::Install],
            "browser",
            None,
            "Install an extension",
        ),
        spec(
            "browser.extension_remove",
            Domain::Browser,
            "extension_remove",
            e![string("id")],
            Risk::R3,
            &["browser:write"],
            e![Effect::Uninstall],
            "browser",
            None,
            "Remove an extension",
        ),
        spec(
            "browser.permissions",
            Domain::Browser,
            "permissions",
            e![],
            Risk::R0,
            &["browser:read"],
            e![Effect::Read],
            "browser",
            None,
            "List site permissions",
        ),
        spec(
            "browser.permission_set",
            Domain::Browser,
            "permission_set",
            e![text("site"), r#enum("state", &["allow", "block", "ask"])],
            Risk::R3,
            &["browser:security"],
            e![Effect::Security],
            "browser",
            None,
            "Change a site permission",
        ),
        // ---------------- system ----------------
        spec(
            "system.status",
            Domain::System,
            "status",
            e![],
            Risk::R0,
            &["system:read"],
            e![Effect::Read],
            "system",
            None,
            "Read host, uptime, load, memory and kernel status",
        ),
        spec(
            "system.info",
            Domain::System,
            "info",
            e![],
            Risk::R0,
            &["system:read"],
            e![Effect::Read],
            "system",
            None,
            "Read operating-system and hardware identity",
        ),
        spec(
            "system.notify",
            Domain::System,
            "notify",
            e![string("summary"), opt("body", ArgType::String)],
            Risk::R1,
            &["system:notify"],
            e![Effect::Open],
            "system",
            None,
            "Show a desktop notification",
        ),
        spec(
            "diagnostics.run",
            Domain::Diagnostics,
            "run",
            e![],
            Risk::R0,
            &["system:read"],
            e![Effect::Read],
            "diagnostics",
            None,
            "Run read-only diagnostics (failed units, disk, memory, network)",
        ),
        spec(
            "system.lock",
            Domain::System,
            "lock",
            e![],
            Risk::R1,
            &["session:control"],
            e![Effect::Open],
            "session",
            None,
            "Lock the session",
        ),
        spec(
            "system.logout",
            Domain::System,
            "logout",
            e![],
            Risk::R2,
            &["session:control"],
            e![Effect::Close],
            "session",
            None,
            "End the current session",
        ),
        // ---------------- process ----------------
        spec(
            "process.list",
            Domain::Process,
            "list",
            e![],
            Risk::R0,
            &["process:read"],
            e![Effect::Read],
            "process",
            None,
            "List processes",
        ),
        spec(
            "process.info",
            Domain::Process,
            "info",
            e![int("pid", 1, 4_194_304)],
            Risk::R0,
            &["process:read"],
            e![Effect::Read],
            "process",
            None,
            "Read details for one process",
        ),
        spec(
            "process.kill",
            Domain::Process,
            "kill",
            e![int("pid", 1, 4_194_304)],
            Risk::R2,
            &["process:control"],
            e![Effect::Delete],
            "process",
            None,
            "Terminate a process owned by the user",
        ),
        // ---------------- service ----------------
        spec(
            "service.list",
            Domain::Service,
            "list",
            e![],
            Risk::R0,
            &["service:read"],
            e![Effect::Read],
            "service",
            None,
            "List systemd units and their state",
        ),
        spec(
            "service.status",
            Domain::Service,
            "status",
            e![text("unit")],
            Risk::R0,
            &["service:read"],
            e![Effect::Read],
            "service",
            None,
            "Read one unit's state",
        ),
        spec(
            "service.start",
            Domain::Service,
            "start",
            e![text("unit")],
            Risk::R3,
            &["service:control"],
            e![Effect::Privileged],
            "service",
            None,
            "Start a system unit (OS authorization)",
        ),
        spec(
            "service.stop",
            Domain::Service,
            "stop",
            e![text("unit")],
            Risk::R3,
            &["service:control"],
            e![Effect::Privileged],
            "service",
            None,
            "Stop a system unit (OS authorization)",
        ),
        spec(
            "service.restart",
            Domain::Service,
            "restart",
            e![text("unit")],
            Risk::R3,
            &["service:control"],
            e![Effect::Privileged],
            "service",
            None,
            "Restart a system unit (OS authorization)",
        ),
        // ---------------- user ----------------
        spec(
            "user.whoami",
            Domain::User,
            "whoami",
            e![],
            Risk::R0,
            &["user:read"],
            e![Effect::Read],
            "user",
            None,
            "Read the acting user",
        ),
        spec(
            "user.list",
            Domain::User,
            "list",
            e![],
            Risk::R0,
            &["user:read"],
            e![Effect::Read],
            "user",
            None,
            "List local accounts",
        ),
        spec(
            "user.create",
            Domain::User,
            "create",
            e![text("name")],
            Risk::R3,
            &["user:admin"],
            e![Effect::Account, Effect::Privileged],
            "user",
            None,
            "Create a local account (OS authorization)",
        ),
        spec(
            "user.delete",
            Domain::User,
            "delete",
            e![text("name")],
            Risk::R3,
            &["user:admin"],
            e![Effect::Account, Effect::Delete, Effect::Privileged],
            "user",
            None,
            "Delete a local account (OS authorization)",
        ),
        // ---------------- window ----------------
        spec(
            "window.list",
            Domain::Window,
            "list",
            e![],
            Risk::R0,
            &["window:read"],
            e![Effect::Read],
            "window",
            None,
            "List desktop windows",
        ),
        spec(
            "window.focus",
            Domain::Window,
            "focus",
            e![text("id")],
            Risk::R1,
            &["window:control"],
            e![Effect::Open],
            "window",
            None,
            "Focus a window",
        ),
        spec(
            "window.snap",
            Domain::Window,
            "snap",
            e![
                text("id"),
                r#enum("edge", &["left", "right", "maximized", "restore"])
            ],
            Risk::R1,
            &["window:control"],
            e![Effect::Open],
            "window",
            None,
            "Snap a window to an edge",
        ),
        spec(
            "window.close",
            Domain::Window,
            "close",
            e![text("id")],
            Risk::R2,
            &["window:control"],
            e![Effect::Close],
            "window",
            None,
            "Close a window",
        ),
        // ---------------- device ----------------
        spec(
            "device.list",
            Domain::Device,
            "list",
            e![],
            Risk::R0,
            &["device:read"],
            e![Effect::Read],
            "device",
            None,
            "List supported hardware devices",
        ),
        spec(
            "device.info",
            Domain::Device,
            "info",
            e![text("id")],
            Risk::R0,
            &["device:read"],
            e![Effect::Read],
            "device",
            None,
            "Read details for one device",
        ),
        spec(
            "device.displays",
            Domain::Device,
            "displays",
            e![],
            Risk::R0,
            &["device:read"],
            e![Effect::Read],
            "device",
            None,
            "List displays and their modes",
        ),
        spec(
            "device.audio",
            Domain::Device,
            "audio",
            e![],
            Risk::R0,
            &["device:read"],
            e![Effect::Read],
            "device",
            None,
            "List audio input/output devices",
        ),
        spec(
            "device.bluetooth_scan",
            Domain::Device,
            "bluetooth_scan",
            e![],
            Risk::R0,
            &["device:read"],
            e![Effect::Read],
            "device",
            None,
            "Scan for Bluetooth devices",
        ),
        spec(
            "device.bluetooth_pair",
            Domain::Device,
            "bluetooth_pair",
            e![text("address")],
            Risk::R2,
            &["device:control"],
            e![Effect::Write],
            "device",
            None,
            "Pair a Bluetooth device",
        ),
        spec(
            "device.usb",
            Domain::Device,
            "usb",
            e![],
            Risk::R0,
            &["device:read"],
            e![Effect::Read],
            "device",
            None,
            "List USB devices",
        ),
        // ---------------- network ----------------
        spec(
            "network.status",
            Domain::Network,
            "status",
            e![],
            Risk::R0,
            &["network:read"],
            e![Effect::Read],
            "network",
            None,
            "Read connectivity, addresses, DNS and routes",
        ),
        spec(
            "network.list",
            Domain::Network,
            "list",
            e![],
            Risk::R0,
            &["network:read"],
            e![Effect::Read],
            "network",
            None,
            "List network devices and connections",
        ),
        spec(
            "network.wifi_scan",
            Domain::Network,
            "wifi_scan",
            e![],
            Risk::R0,
            &["network:read"],
            e![Effect::Read],
            "network",
            None,
            "Scan for Wi-Fi networks",
        ),
        spec(
            "network.connect",
            Domain::Network,
            "connect",
            e![string("ssid")],
            Risk::R2,
            &["network:control"],
            e![Effect::Write],
            "network",
            None,
            "Connect to a Wi-Fi network (credentials stay in the OS secret store)",
        ),
        spec(
            "network.disconnect",
            Domain::Network,
            "disconnect",
            e![],
            Risk::R2,
            &["network:control"],
            e![Effect::Write],
            "network",
            None,
            "Disconnect the active network",
        ),
        spec(
            "network.vpn_list",
            Domain::Network,
            "vpn_list",
            e![],
            Risk::R0,
            &["network:read"],
            e![Effect::Read],
            "network",
            None,
            "List configured VPN connections",
        ),
        spec(
            "network.vpn_connect",
            Domain::Network,
            "vpn_connect",
            e![text("name")],
            Risk::R2,
            &["network:control"],
            e![Effect::Write],
            "network",
            None,
            "Activate a configured VPN",
        ),
        spec(
            "diagnostics.network",
            Domain::Diagnostics,
            "network",
            e![],
            Risk::R0,
            &["network:read"],
            e![Effect::Read],
            "diagnostics",
            None,
            "Distinguish link, address, route and DNS failures",
        ),
        // ---------------- storage ----------------
        spec(
            "storage.list",
            Domain::Storage,
            "list",
            e![],
            Risk::R0,
            &["storage:read"],
            e![Effect::Read],
            "storage",
            None,
            "List block devices, filesystems and usage",
        ),
        spec(
            "storage.info",
            Domain::Storage,
            "info",
            e![text("device")],
            Risk::R0,
            &["storage:read"],
            e![Effect::Read],
            "storage",
            None,
            "Read details for one block device",
        ),
        spec(
            "storage.mount",
            Domain::Storage,
            "mount",
            e![text("device"), text("mountpoint")],
            Risk::R3,
            &["storage:mount"],
            e![Effect::Privileged],
            "storage",
            None,
            "Mount a removable device (OS authorization)",
        ),
        spec(
            "storage.unmount",
            Domain::Storage,
            "unmount",
            e![text("device")],
            Risk::R2,
            &["storage:mount"],
            e![Effect::Write],
            "storage",
            None,
            "Unmount a removable device",
        ),
        spec(
            "storage.format",
            Domain::Storage,
            "format",
            e![text("device"), r#enum("fstype", &["ext4", "vfat", "exfat"])],
            Risk::R3,
            &["storage:format"],
            e![Effect::Delete, Effect::Privileged],
            "storage",
            None,
            "Format a device, destroying its contents (OS authorization)",
        ),
        spec(
            "storage.eject",
            Domain::Storage,
            "eject",
            e![text("device")],
            Risk::R2,
            &["storage:mount"],
            e![Effect::Write],
            "storage",
            None,
            "Safely eject a removable device",
        ),
        // ---------------- power ----------------
        spec(
            "power.status",
            Domain::Power,
            "status",
            e![],
            Risk::R0,
            &["power:read"],
            e![Effect::Read],
            "power",
            None,
            "Read power source, battery and suspend capability",
        ),
        spec(
            "power.suspend",
            Domain::Power,
            "suspend",
            e![],
            Risk::R3,
            &["power:control"],
            e![Effect::Privileged],
            "power",
            None,
            "Suspend the system",
        ),
        spec(
            "power.hibernate",
            Domain::Power,
            "hibernate",
            e![],
            Risk::R3,
            &["power:control"],
            e![Effect::Privileged],
            "power",
            None,
            "Hibernate the system",
        ),
        spec(
            "power.reboot",
            Domain::Power,
            "reboot",
            e![],
            Risk::R3,
            &["power:control"],
            e![Effect::Privileged],
            "power",
            None,
            "Reboot the system",
        ),
        spec(
            "power.shutdown",
            Domain::Power,
            "shutdown",
            e![],
            Risk::R3,
            &["power:control"],
            e![Effect::Privileged],
            "power",
            None,
            "Shut down the system",
        ),
        spec(
            "power.brightness_get",
            Domain::Power,
            "brightness_get",
            e![],
            Risk::R0,
            &["power:read"],
            e![Effect::Read],
            "power",
            None,
            "Read display brightness",
        ),
        spec(
            "power.brightness_set",
            Domain::Power,
            "brightness_set",
            e![int("percent", 0, 100)],
            Risk::R2,
            &["power:control"],
            e![Effect::Write],
            "power",
            None,
            "Set display brightness",
        ),
        spec(
            "power.profile_set",
            Domain::Power,
            "profile_set",
            e![r#enum(
                "profile",
                &["power-saver", "balanced", "performance"]
            )],
            Risk::R2,
            &["power:control"],
            e![Effect::Write],
            "power",
            None,
            "Select a power profile",
        ),
        // ---------------- settings ----------------
        spec(
            "settings.list",
            Domain::Settings,
            "list",
            e![],
            Risk::R0,
            &["settings:read"],
            e![Effect::Read],
            "settings",
            None,
            "List supported settings keys",
        ),
        spec(
            "settings.get",
            Domain::Settings,
            "get",
            e![text("key")],
            Risk::R0,
            &["settings:read"],
            e![Effect::Read],
            "settings",
            None,
            "Read a setting",
        ),
        spec(
            "settings.set",
            Domain::Settings,
            "set",
            e![text("key"), opt("value", ArgType::Value)],
            Risk::R2,
            &["settings:write"],
            e![Effect::Write],
            "settings",
            None,
            "Change a setting (value validated against the key's schema)",
        ),
        spec(
            "settings.open",
            Domain::Settings,
            "open",
            e![text("page")],
            Risk::R1,
            &["settings:read"],
            e![Effect::Open],
            "settings",
            None,
            "Open the Settings application at a page",
        ),
        spec(
            "settings.reset",
            Domain::Settings,
            "reset",
            e![text("key")],
            Risk::R2,
            &["settings:write"],
            e![Effect::Write],
            "settings",
            None,
            "Reset a setting to its default",
        ),
        // ---------------- file ----------------
        spec(
            "file.list",
            Domain::File,
            "list",
            e![path("path")],
            Risk::R0,
            &["file:read"],
            e![Effect::Read],
            "file",
            None,
            "List a directory",
        ),
        spec(
            "file.read",
            Domain::File,
            "read",
            e![path("path")],
            Risk::R0,
            &["file:read"],
            e![Effect::Read],
            "file",
            None,
            "Read a text file",
        ),
        spec(
            "file.write",
            Domain::File,
            "write",
            e![path("path"), string("content")],
            Risk::R2,
            &["file:write"],
            e![Effect::Write],
            "file",
            None,
            "Create or overwrite a text file",
        ),
        spec(
            "file.mkdir",
            Domain::File,
            "mkdir",
            e![path("path")],
            Risk::R2,
            &["file:write"],
            e![Effect::Write],
            "file",
            None,
            "Create a directory",
        ),
        spec(
            "file.copy",
            Domain::File,
            "copy",
            e![path("source"), path("dest")],
            Risk::R2,
            &["file:write"],
            e![Effect::Write],
            "file",
            None,
            "Copy a file or directory",
        ),
        spec(
            "file.move",
            Domain::File,
            "move",
            e![path("source"), path("dest")],
            Risk::R2,
            &["file:write"],
            e![Effect::Write, Effect::Delete],
            "file",
            None,
            "Move or rename a file or directory",
        ),
        spec(
            "file.delete",
            Domain::File,
            "delete",
            e![path("path")],
            Risk::R3,
            &["file:delete"],
            e![Effect::Delete],
            "file",
            None,
            "Delete a file or directory permanently",
        ),
        spec(
            "file.search",
            Domain::File,
            "search",
            e![path("path"), string("query")],
            Risk::R0,
            &["file:read"],
            e![Effect::Read],
            "file",
            None,
            "Search file names and text under a directory",
        ),
        spec(
            "file.info",
            Domain::File,
            "info",
            e![path("path")],
            Risk::R0,
            &["file:read"],
            e![Effect::Read],
            "file",
            None,
            "Read file metadata",
        ),
        spec(
            "file.open",
            Domain::File,
            "open",
            e![path("path")],
            Risk::R1,
            &["file:read", "app:launch"],
            e![Effect::Open, Effect::Read],
            "file",
            None,
            "Open a file with its default application",
        ),
        // ---------------- update / recovery ----------------
        spec(
            "update.check",
            Domain::Update,
            "check",
            e![],
            Risk::R0,
            &["update:read"],
            e![Effect::Read],
            "update",
            None,
            "Check for updates without installing (contacts configured package sources)",
        ),
        spec(
            "update.apply",
            Domain::Update,
            "apply",
            e![],
            Risk::R3,
            &["update:apply"],
            e![Effect::Install, Effect::Privileged],
            "update",
            None,
            "Install all pending updates (OS authorization)",
        ),
        spec(
            "recovery.list",
            Domain::Recovery,
            "list",
            e![],
            Risk::R0,
            &["recovery:read"],
            e![Effect::Read],
            "recovery",
            None,
            "List recovery entries and previous kernels",
        ),
        spec(
            "recovery.create",
            Domain::Recovery,
            "create",
            e![string("label")],
            Risk::R3,
            &["recovery:write"],
            e![Effect::Privileged],
            "recovery",
            None,
            "Create a restore point (OS authorization)",
        ),
    ]
});

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn catalogue_is_structurally_valid() {
        let problems = Catalogue::validate();
        assert!(problems.is_empty(), "{:#?}", problems);
    }

    #[test]
    fn catalogue_is_sufficiently_comprehensive() {
        // WUN-AI-003: every domain named in the architecture has commands.
        for d in Domain::ALL {
            assert!(
                Catalogue::trace()
                    .iter()
                    .any(|(dd, cmds)| *dd == *d && !cmds.is_empty()),
                "domain {} has no commands",
                d.as_str()
            );
        }
        assert!(Catalogue::all().len() >= 90);
    }

    #[test]
    fn spec_examples_resolve_to_registered_commands() {
        assert!(Catalogue::get(Domain::App, "open").is_some());
        assert!(Catalogue::get(Domain::Browser, "search").is_some());
        assert!(Catalogue::get(Domain::Browser, "find").is_some());
        assert!(Catalogue::get(Domain::Browser, "click").is_some());
        assert!(Catalogue::get(Domain::Browser, "fill").is_some());
        assert!(Catalogue::get(Domain::Browser, "review").is_some());
        assert!(Catalogue::get(Domain::Browser, "submit").is_some());
        assert!(Catalogue::get(Domain::System, "status").is_some());
        assert!(Catalogue::get(Domain::Process, "list").is_some());
        assert!(Catalogue::get(Domain::Device, "list").is_some());
        assert!(Catalogue::get(Domain::Network, "status").is_some());
        assert!(Catalogue::get(Domain::Storage, "list").is_some());
        assert!(Catalogue::get(Domain::Power, "status").is_some());
        assert!(Catalogue::get(Domain::Settings, "set").is_some());
        assert!(Catalogue::get(Domain::File, "copy").is_some());
        // Unregistered operations must not resolve.
        assert!(Catalogue::get(Domain::File, "exec").is_none());
        assert!(Catalogue::get(Domain::System, "shell").is_none());
    }

    #[test]
    fn risk_tiers_are_monotonic_with_effects() {
        for c in Catalogue::all() {
            if c.effects.contains(&Effect::Delete) || c.effects.contains(&Effect::Privileged) {
                assert!(c.risk >= Risk::R2, "{}", c.id);
            }
            if c.effects.contains(&Effect::Privileged) {
                assert_eq!(c.risk, Risk::R3, "{}", c.id);
            }
        }
    }
}
