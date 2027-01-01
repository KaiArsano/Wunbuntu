//! Fenestra Command Language (FCL): lexer, parser, type checker, canonical AST.
//!
//! FCL is a small, line-oriented, typed command language (see
//! `docs/AI/language-architecture.md`). Each line is one operation. This crate
//! converts text into [`Command`] values whose arguments have been checked
//! against the versioned [`fcl_catalogue`] schema, and rejects everything else:
//! unknown domains/verbs, wrong argument counts or types, unquoted content
//! where a quoted string is required, malformed paths/URLs, references that no
//! earlier command could have produced, and any option that is not registered.
//!
//! FCL has no `eval`, `exec`, shell escape or scripting. Strings are data.

use fcl_catalogue::{ArgType, Catalogue, CommandSpec, Domain, Effect, RefKind, Risk};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::fmt;

// ---------------------------------------------------------------------------
// Errors
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ErrorKind {
    Lex,
    UnknownDomain,
    UnknownVerb,
    ArgCount,
    ArgType,
    UnknownReference,
    UnknownOption,
    InvalidPath,
    InvalidUrl,
    InvalidValue,
    Empty,
}

impl fmt::Display for ErrorKind {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            ErrorKind::Lex => "lex",
            ErrorKind::UnknownDomain => "unknown-domain",
            ErrorKind::UnknownVerb => "unknown-verb",
            ErrorKind::ArgCount => "argument-count",
            ErrorKind::ArgType => "argument-type",
            ErrorKind::UnknownReference => "unknown-reference",
            ErrorKind::UnknownOption => "unknown-option",
            ErrorKind::InvalidPath => "invalid-path",
            ErrorKind::InvalidUrl => "invalid-url",
            ErrorKind::InvalidValue => "invalid-value",
            ErrorKind::Empty => "empty",
        })
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct FclError {
    pub line: usize,
    pub column: usize,
    pub kind: ErrorKind,
    pub message: String,
}

impl FclError {
    fn new(line: usize, column: usize, kind: ErrorKind, message: impl Into<String>) -> Self {
        Self {
            line,
            column,
            kind,
            message: message.into(),
        }
    }
}

impl fmt::Display for FclError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "{}:{}: {}: {}",
            self.line, self.column, self.kind, self.message
        )
    }
}
impl std::error::Error for FclError {}

// ---------------------------------------------------------------------------
// AST
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Value {
    Text(String),
    Str(String),
    Path(String),
    Ref { name: String, kind: RefKind },
    Int(i64),
    Bool(bool),
    Enum(String),
    Url(String),
}

impl Value {
    pub fn as_str(&self) -> Option<&str> {
        match self {
            Value::Text(s) | Value::Str(s) | Value::Path(s) | Value::Enum(s) | Value::Url(s) => {
                Some(s)
            }
            Value::Ref { name, .. } => Some(name),
            _ => None,
        }
    }
    pub fn kind(&self) -> &'static str {
        match self {
            Value::Text(_) => "text",
            Value::Str(_) => "string",
            Value::Path(_) => "path",
            Value::Ref { .. } => "ref",
            Value::Int(_) => "int",
            Value::Bool(_) => "bool",
            Value::Enum(_) => "enum",
            Value::Url(_) => "url",
        }
    }
}

impl fmt::Display for Value {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Value::Text(s) | Value::Path(s) | Value::Enum(s) | Value::Url(s) => f.write_str(s),
            Value::Str(s) => write!(f, "{:?}", s),
            Value::Ref { name, .. } => write!(f, "@{}", name),
            Value::Int(i) => write!(f, "{}", i),
            Value::Bool(b) => write!(f, "{}", b),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Arg {
    pub name: String,
    pub value: Value,
}

/// One typed, schema-checked FCL operation — the canonical form every
/// execution path (model-generated, user-entered, plugin-suggested) passes.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Command {
    pub id: String,
    pub domain: Domain,
    pub verb: String,
    pub args: Vec<Arg>,
    pub risk: Risk,
    pub scopes: Vec<String>,
    pub effects: Vec<Effect>,
    pub adapter: String,
    pub produces: Option<RefKind>,
    pub version: u32,
    pub summary: String,
    /// 1-based line in the source plan.
    pub source_line: usize,
}

impl Command {
    pub fn arg(&self, name: &str) -> Option<&Value> {
        self.args.iter().find(|a| a.name == name).map(|a| &a.value)
    }
    /// Deterministic JSON used for approval digests and audit records.
    pub fn canonical_json(&self) -> String {
        let mut m: BTreeMap<String, serde_json::Value> = BTreeMap::new();
        m.insert("id".into(), self.id.clone().into());
        m.insert("domain".into(), self.domain.as_str().into());
        m.insert("verb".into(), self.verb.clone().into());
        let args: BTreeMap<String, serde_json::Value> = self
            .args
            .iter()
            .map(|a| (a.name.clone(), serde_json::to_value(&a.value).unwrap()))
            .collect();
        m.insert("args".into(), serde_json::to_value(args).unwrap());
        m.insert("version".into(), self.version.into());
        serde_json::to_string(&m).unwrap()
    }
    /// Render back to FCL source text.
    pub fn to_fcl(&self) -> String {
        let mut out = format!("{} {}", self.domain.as_str(), self.verb);
        for a in &self.args {
            match &a.value {
                Value::Str(s) => out.push_str(&format!(" {:?}", s)),
                Value::Text(s) | Value::Path(s) | Value::Enum(s) | Value::Url(s) => {
                    out.push_str(&format!(" {}", quote_if_needed(s)))
                }
                other => out.push_str(&format!(" {}", other)),
            }
        }
        out
    }
}

fn quote_if_needed(s: &str) -> String {
    if s.chars()
        .any(|c| c.is_whitespace() || c == '"' || c == '@' || c == '#')
        || s.is_empty()
    {
        format!("{:?}", s)
    } else {
        s.to_string()
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Default)]
pub struct Plan {
    pub commands: Vec<Command>,
    pub catalogue_version: u32,
}

impl Plan {
    pub fn to_fcl(&self) -> String {
        self.commands
            .iter()
            .map(|c| c.to_fcl())
            .collect::<Vec<_>>()
            .join("\n")
    }
    pub fn max_risk(&self) -> Risk {
        self.commands
            .iter()
            .map(|c| c.risk)
            .max()
            .unwrap_or(Risk::R0)
    }
    pub fn needs_approval(&self) -> Vec<&Command> {
        self.commands
            .iter()
            .filter(|c| c.risk >= Risk::R2)
            .collect()
    }
}

// ---------------------------------------------------------------------------
// Lexer
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, PartialEq, Eq)]
enum Tok {
    Word(String),
    Str(String),
    Ref(String),
    Newline,
}
#[derive(Debug, Clone)]
struct STok {
    tok: Tok,
    line: usize,
    col: usize,
}

fn lex(src: &str) -> Result<Vec<STok>, FclError> {
    let mut out = Vec::new();
    let chars: Vec<char> = src.chars().collect();
    let (mut i, mut line, mut col) = (0usize, 1usize, 1usize);
    macro_rules! bump {
        () => {{
            if chars[i] == '\n' {
                line += 1;
                col = 1;
            } else {
                col += 1;
            }
            i += 1;
        }};
    }
    while i < chars.len() {
        let c = chars[i];
        if c == '\n' {
            out.push(STok {
                tok: Tok::Newline,
                line,
                col,
            });
            bump!();
        } else if c.is_whitespace() {
            bump!();
        } else if c == '#' {
            while i < chars.len() && chars[i] != '\n' {
                bump!();
            }
        } else if c == '"' {
            let (l, cl) = (line, col);
            bump!();
            let mut s = String::new();
            let mut closed = false;
            while i < chars.len() {
                let d = chars[i];
                if d == '"' {
                    closed = true;
                    bump!();
                    break;
                }
                if d == '\\' {
                    bump!();
                    if i >= chars.len() {
                        break;
                    }
                    let e = chars[i];
                    let rep: Option<char> = match e {
                        'n' => Some('\n'),
                        't' => Some('\t'),
                        'r' => Some('\r'),
                        '\\' => Some('\\'),
                        '"' => Some('"'),
                        '0' => Some('\0'),
                        'u' => {
                            // \u{XXXX}
                            if i + 1 < chars.len() && chars[i + 1] == '{' {
                                let mut j = i + 2;
                                let mut hex = String::new();
                                while j < chars.len() && chars[j] != '}' && hex.len() < 6 {
                                    hex.push(chars[j]);
                                    j += 1;
                                }
                                match u32::from_str_radix(&hex, 16).ok().and_then(char::from_u32) {
                                    Some(ch) => {
                                        for _ in 0..(j - i) {
                                            bump!();
                                        }
                                        Some(ch)
                                    }
                                    None => {
                                        return Err(FclError::new(
                                            l,
                                            cl,
                                            ErrorKind::Lex,
                                            "invalid \\u escape",
                                        ))
                                    }
                                }
                            } else {
                                return Err(FclError::new(
                                    l,
                                    cl,
                                    ErrorKind::Lex,
                                    "invalid \\u escape",
                                ));
                            }
                        }
                        other => {
                            return Err(FclError::new(
                                l,
                                cl,
                                ErrorKind::Lex,
                                format!("unknown escape \\{}", other),
                            ))
                        }
                    };
                    if let Some(ch) = rep {
                        s.push(ch);
                    }
                    bump!();
                    continue;
                }
                if d.is_control() && d != '\t' {
                    return Err(FclError::new(
                        l,
                        cl,
                        ErrorKind::Lex,
                        "control character inside string",
                    ));
                }
                s.push(d);
                bump!();
            }
            if !closed {
                return Err(FclError::new(l, cl, ErrorKind::Lex, "unterminated string"));
            }
            out.push(STok {
                tok: Tok::Str(s),
                line: l,
                col: cl,
            });
        } else if c == '@' {
            let (l, cl) = (line, col);
            bump!();
            let mut s = String::new();
            while i < chars.len()
                && !chars[i].is_whitespace()
                && !matches!(chars[i], '"' | '#' | '@')
            {
                s.push(chars[i]);
                bump!();
            }
            if s.is_empty() {
                return Err(FclError::new(
                    l,
                    cl,
                    ErrorKind::Lex,
                    "empty reference after '@'",
                ));
            }
            out.push(STok {
                tok: Tok::Ref(s),
                line: l,
                col: cl,
            });
        } else {
            let (l, cl) = (line, col);
            let mut s = String::new();
            while i < chars.len()
                && !chars[i].is_whitespace()
                && !matches!(chars[i], '"' | '#' | '@' | '\n')
            {
                s.push(chars[i]);
                bump!();
            }
            out.push(STok {
                tok: Tok::Word(s),
                line: l,
                col: cl,
            });
        }
    }
    Ok(out)
}

// ---------------------------------------------------------------------------
// Parser / type checker
// ---------------------------------------------------------------------------

const OPEN_KINDS: &[(&str, &str)] = &[
    ("app", "app.open"),
    ("cli", "app.open"),
    ("file", "file.open"),
    ("settings", "settings.open"),
    ("browser", "browser.select"),
];

fn valid_path(p: &str) -> bool {
    !p.is_empty() && !p.contains('\0') && p.len() <= 4096 && !p.contains("//")
}

fn valid_url(u: &str) -> bool {
    (u.starts_with("http://") || u.starts_with("https://"))
        && !u.contains(char::is_whitespace)
        && !u.contains('\0')
}

fn check_against(
    spec: &CommandSpec,
    tok: &STok,
    ty: &ArgType,
    idx: usize,
) -> Result<Value, FclError> {
    let err = |kind: ErrorKind, msg: String| Err(FclError::new(tok.line, tok.col, kind, msg));
    let name = spec.args[idx].name;
    match (&tok.tok, ty) {
        (Tok::Word(w) | Tok::Str(w), ArgType::Text) => Ok(Value::Text(w.clone())),
        (Tok::Str(s), ArgType::String) => Ok(Value::Str(s.clone())),
        (Tok::Word(_) | Tok::Ref(_) | Tok::Newline, ArgType::String) => err(
            ErrorKind::ArgType,
            format!("argument {} ({}) must be a quoted string", idx + 1, name),
        ),
        (Tok::Word(w) | Tok::Str(w), ArgType::Path) => {
            if valid_path(w) {
                Ok(Value::Path(w.clone()))
            } else {
                err(
                    ErrorKind::InvalidPath,
                    format!("argument {} ({}) is not a valid path", idx + 1, name),
                )
            }
        }
        (Tok::Ref(_), ArgType::Path) => err(
            ErrorKind::ArgType,
            format!("argument {} ({}) must be a path", idx + 1, name),
        ),
        (Tok::Ref(r), ArgType::Ref(kind)) => Ok(Value::Ref {
            name: r.clone(),
            kind: *kind,
        }),
        (_, ArgType::Ref(kind)) => err(
            ErrorKind::ArgType,
            format!(
                "argument {} ({}) must be a typed reference @name of kind {}",
                idx + 1,
                name,
                kind_name(*kind)
            ),
        ),
        (Tok::Word(w), ArgType::Int { min, max }) => match w.parse::<i64>() {
            Ok(v) if v >= *min && v <= *max => Ok(Value::Int(v)),
            Ok(v) => err(
                ErrorKind::InvalidValue,
                format!(
                    "argument {} ({}) = {} is outside {}..{}",
                    idx + 1,
                    name,
                    v,
                    min,
                    max
                ),
            ),
            Err(_) => err(
                ErrorKind::ArgType,
                format!("argument {} ({}) must be an integer", idx + 1, name),
            ),
        },
        (Tok::Word(w), ArgType::Bool) => match w.as_str() {
            "true" => Ok(Value::Bool(true)),
            "false" => Ok(Value::Bool(false)),
            _ => err(
                ErrorKind::ArgType,
                format!("argument {} ({}) must be true or false", idx + 1, name),
            ),
        },
        (Tok::Word(w) | Tok::Str(w), ArgType::Enum(values)) => {
            if values.contains(w) {
                Ok(Value::Enum(w.clone()))
            } else {
                err(
                    ErrorKind::InvalidValue,
                    format!(
                        "argument {} ({}) must be one of {}",
                        idx + 1,
                        name,
                        values.join(", ")
                    ),
                )
            }
        }
        (Tok::Word(w) | Tok::Str(w), ArgType::Url) => {
            if valid_url(w) {
                Ok(Value::Url(w.clone()))
            } else {
                err(
                    ErrorKind::InvalidUrl,
                    format!("argument {} ({}) must be an http(s) URL", idx + 1, name),
                )
            }
        }
        (Tok::Str(s), ArgType::Value) => Ok(Value::Str(s.clone())),
        (Tok::Word(w), ArgType::Value) => {
            if let Ok(v) = w.parse::<i64>() {
                Ok(Value::Int(v))
            } else if w == "true" || w == "false" {
                Ok(Value::Bool(w == "true"))
            } else if valid_path(w) {
                Ok(Value::Text(w.clone()))
            } else {
                err(
                    ErrorKind::InvalidValue,
                    format!("argument {} ({}) is not a valid value", idx + 1, name),
                )
            }
        }
        (Tok::Ref(_), ArgType::Value) => err(
            ErrorKind::ArgType,
            format!("argument {} ({}) cannot be a reference", idx + 1, name),
        ),
        (Tok::Newline, _) => err(
            ErrorKind::ArgCount,
            format!("missing argument {} ({})", idx + 1, name),
        ),
        _ => err(
            ErrorKind::ArgType,
            format!(
                "argument {} ({}) has the wrong type; expected {}",
                idx + 1,
                name,
                type_name(ty)
            ),
        ),
    }
}

fn type_name(ty: &ArgType) -> &'static str {
    match ty {
        ArgType::Text => "a word or quoted string",
        ArgType::String => "a quoted string",
        ArgType::Path => "a path",
        ArgType::Ref(_) => "a typed @reference",
        ArgType::Int { .. } => "an integer",
        ArgType::Bool => "true or false",
        ArgType::Enum(_) => "one of the listed values",
        ArgType::Url => "an http(s) URL",
        ArgType::Value => "a value",
    }
}

fn kind_name(k: RefKind) -> &'static str {
    match k {
        RefKind::Element => "element",
        RefKind::Page => "page",
        RefKind::Tab => "tab",
        RefKind::Window => "window",
        RefKind::Form => "form",
        RefKind::Item => "item",
    }
}

fn build(spec: &'static CommandSpec, values: Vec<Value>, line: usize) -> Command {
    let args = spec
        .args
        .iter()
        .zip(values.iter())
        .map(|(a, v)| Arg {
            name: a.name.to_string(),
            value: v.clone(),
        })
        .collect();
    Command {
        id: spec.id.to_string(),
        domain: spec.domain,
        verb: spec.verb.to_string(),
        args,
        risk: spec.risk,
        scopes: spec.scopes.iter().map(|s| s.to_string()).collect(),
        effects: spec.effects.clone(),
        adapter: spec.adapter.to_string(),
        produces: spec.produces,
        version: spec.version,
        summary: spec.summary.to_string(),
        source_line: line,
    }
}

/// Parse one command line into a typed [`Command`].
pub fn parse_line(line: &str, line_no: usize) -> Result<Option<Command>, FclError> {
    let toks = lex(line)?;
    if toks.is_empty() || matches!(toks[0].tok, Tok::Newline) {
        return Ok(None);
    }
    parse_tokens(&toks, line_no).map(Some)
}

fn parse_tokens(toks: &[STok], line: usize) -> Result<Command, FclError> {
    let body: Vec<&STok> = toks.iter().filter(|t| t.tok != Tok::Newline).collect();
    let first = &body[0];
    let head = match &first.tok {
        Tok::Word(w) => w.clone(),
        Tok::Str(_) => {
            return Err(FclError::new(
                first.line,
                first.col,
                ErrorKind::UnknownDomain,
                "a command must start with a domain or 'open'",
            ))
        }
        Tok::Ref(_) => {
            return Err(FclError::new(
                first.line,
                first.col,
                ErrorKind::UnknownDomain,
                "a command cannot start with a reference",
            ))
        }
        Tok::Newline => unreachable!(),
    };

    // Options: `--name value` pairs must come last and must be registered.
    let mut options: BTreeMap<String, String> = BTreeMap::new();
    let mut split = body.len();
    for (i, t) in body.iter().enumerate().skip(2) {
        if let Tok::Word(w) = &t.tok {
            if w.starts_with("--") {
                split = i;
                break;
            }
        }
    }
    let mut i = split;
    while i < body.len() {
        let k = match &body[i].tok {
            Tok::Word(w) if w.starts_with("--") => w.trim_start_matches('-').to_string(),
            Tok::Word(w) => {
                return Err(FclError::new(
                    body[i].line,
                    body[i].col,
                    ErrorKind::UnknownOption,
                    format!("unexpected token '{}' after options", w),
                ))
            }
            _ => {
                return Err(FclError::new(
                    body[i].line,
                    body[i].col,
                    ErrorKind::UnknownOption,
                    "malformed option",
                ))
            }
        };
        if k != "as" {
            return Err(FclError::new(
                body[i].line,
                body[i].col,
                ErrorKind::UnknownOption,
                format!("unknown option --{} (only --as is registered)", k),
            ));
        }
        let v = body.get(i + 1).ok_or_else(|| {
            FclError::new(
                body[i].line,
                body[i].col,
                ErrorKind::UnknownOption,
                "option --as needs a value",
            )
        })?;
        let name = match &v.tok {
            Tok::Word(w) | Tok::Str(w) => w.clone(),
            _ => {
                return Err(FclError::new(
                    v.line,
                    v.col,
                    ErrorKind::UnknownOption,
                    "option --as needs a name",
                ))
            }
        };
        if name.is_empty()
            || !name
                .chars()
                .all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_')
        {
            return Err(FclError::new(
                v.line,
                v.col,
                ErrorKind::UnknownOption,
                "--as name must be alphanumeric",
            ));
        }
        options.insert(k, name);
        i += 2;
    }
    let body = &body[..split];

    let (spec, values): (&'static CommandSpec, Vec<Value>) = if head == "open" {
        let kind_tok = body.get(1).ok_or_else(|| {
            FclError::new(
                first.line,
                first.col,
                ErrorKind::ArgCount,
                "open needs a kind: app, cli, file, settings or browser",
            )
        })?;
        let kind = match &kind_tok.tok {
            Tok::Word(w) => w.clone(),
            _ => {
                return Err(FclError::new(
                    kind_tok.line,
                    kind_tok.col,
                    ErrorKind::UnknownVerb,
                    "open kind must be app, cli, file, settings or browser",
                ))
            }
        };
        let Some((_, id)) = OPEN_KINDS.iter().find(|(k, _)| *k == kind) else {
            return Err(FclError::new(
                kind_tok.line,
                kind_tok.col,
                ErrorKind::UnknownVerb,
                format!("unknown open kind '{}'", kind),
            ));
        };
        let spec = Catalogue::by_id(id).expect("registered");
        let target = body.get(2).ok_or_else(|| {
            FclError::new(
                kind_tok.line,
                kind_tok.col,
                ErrorKind::ArgCount,
                format!("open {} needs a target", kind),
            )
        })?;
        if body.len() > 3 {
            return Err(FclError::new(
                body[3].line,
                body[3].col,
                ErrorKind::ArgCount,
                format!("open {} takes exactly one target", kind),
            ));
        }
        let value = check_against(spec, target, &spec.args[0].ty, 0)?;
        (spec, vec![value])
    } else {
        let domain = Domain::parse(&head).ok_or_else(|| {
            FclError::new(
                first.line,
                first.col,
                ErrorKind::UnknownDomain,
                format!("unknown domain '{}'", head),
            )
        })?;
        let verb_tok = body.get(1).ok_or_else(|| {
            FclError::new(
                first.line,
                first.col,
                ErrorKind::UnknownVerb,
                format!("{} needs a verb", head),
            )
        })?;
        let verb = match &verb_tok.tok {
            Tok::Word(w) => w.clone(),
            _ => {
                return Err(FclError::new(
                    verb_tok.line,
                    verb_tok.col,
                    ErrorKind::UnknownVerb,
                    "verb must be a word",
                ))
            }
        };
        let spec = Catalogue::get(domain, &verb).ok_or_else(|| {
            FclError::new(
                verb_tok.line,
                verb_tok.col,
                ErrorKind::UnknownVerb,
                format!("{}.{} is not a registered command", head, verb),
            )
        })?;
        let given = body.len() - 2;
        if !spec.positional_count(given) {
            if given < spec.required_args() {
                return Err(FclError::new(
                    verb_tok.line,
                    verb_tok.col,
                    ErrorKind::ArgCount,
                    format!(
                        "{} needs {} argument(s) {}, got {}",
                        spec.id,
                        spec.required_args(),
                        arg_names(spec, false),
                        given
                    ),
                ));
            }
            return Err(FclError::new(
                body[2 + spec.args.len()].line,
                body[2 + spec.args.len()].col,
                ErrorKind::ArgCount,
                format!(
                    "{} takes at most {} argument(s) {}",
                    spec.id,
                    spec.args.len(),
                    arg_names(spec, true)
                ),
            ));
        }
        let mut values = Vec::new();
        for (idx, tok) in body[2..].iter().enumerate() {
            values.push(check_against(spec, tok, &spec.args[idx].ty, idx)?);
        }
        (spec, values)
    };
    // `--as` is validated above; the produced reference keeps its catalogue kind and the
    // broker mints handles under the plan's scope at execution time.
    let _ = options;
    Ok(build(spec, values, line))
}

fn arg_names(spec: &CommandSpec, all: bool) -> String {
    spec.args
        .iter()
        .filter(|a| all || !a.optional)
        .map(|a| format!("<{}>", a.name))
        .collect::<Vec<_>>()
        .join(" ")
}

/// Parse a whole program (multi-line). Fails on the first error.
pub fn parse_program(src: &str) -> Result<Plan, FclError> {
    let errors = validate(src);
    if let Some(e) = errors.first() {
        return Err(e.clone());
    }
    Ok(Plan {
        commands: parse_lenient(src).0,
        catalogue_version: Catalogue::version(),
    })
}

/// Parse, collecting every error instead of stopping at the first.
pub fn parse_lenient(src: &str) -> (Vec<Command>, Vec<FclError>) {
    let mut cmds = Vec::new();
    let mut errors = Vec::new();
    let toks = match lex(src) {
        Ok(t) => t,
        Err(e) => return (cmds, vec![e]),
    };
    let mut line_toks: Vec<STok> = Vec::new();
    for t in toks {
        if t.tok == Tok::Newline {
            if !line_toks.is_empty() {
                match parse_tokens(&line_toks, line_toks[0].line) {
                    Ok(c) => cmds.push(c),
                    Err(e) => errors.push(e),
                }
            }
            line_toks.clear();
        } else {
            line_toks.push(t);
        }
    }
    if !line_toks.is_empty() {
        match parse_tokens(&line_toks, line_toks[0].line) {
            Ok(c) => cmds.push(c),
            Err(e) => errors.push(e),
        }
    }
    let ref_errors = check_references(&cmds);
    errors.extend(ref_errors);
    (cmds, errors)
}

/// Validate syntax and schema; returns all errors (empty when valid).
pub fn validate(src: &str) -> Vec<FclError> {
    parse_lenient(src).1
}

/// Plan-level reference check: a `@name` of kind K is only legal when an
/// earlier command in the same plan could have produced a K. Live handles,
/// expiry and scope are checked again by the broker at execution time.
fn check_references(cmds: &[Command]) -> Vec<FclError> {
    let mut errors = Vec::new();
    let mut produced: Vec<RefKind> = Vec::new();
    for c in cmds {
        for a in &c.args {
            if let Value::Ref { name, kind } = &a.value {
                if !produced.contains(kind) {
                    errors.push(FclError::new(c.source_line, 1, ErrorKind::UnknownReference,
                        format!("@{} ({}) is not produced by any earlier command in this plan; {} requires an earlier command that produces a {} reference",
                            name, kind_name(*kind), c.id, kind_name(*kind))));
                }
            }
        }
        if let Some(k) = c.produces {
            produced.push(k);
        }
    }
    errors
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ok(src: &str) -> Plan {
        let p = parse_program(src);
        assert!(p.is_ok(), "expected ok: {:?} for {:?}", p.err(), src);
        p.unwrap()
    }
    fn err(src: &str, kind: ErrorKind) -> FclError {
        let e = parse_program(src).expect_err(src);
        assert_eq!(e.kind, kind, "{} -> {} ({:?})", src, e, kind);
        e
    }

    #[test]
    fn every_spec_example_parses() {
        let plan = ok(concat!(
            "open app Firefox\n",
            "open cli Terminal\n",
            "open file ~/Documents/notes.txt\n",
            "open settings display\n",
            "open browser Firefox\n",
            "browser search \"Volcanoes eruption\"\n",
            "system status\n",
            "process list\n",
            "device list\n",
            "network status\n",
            "storage list\n",
            "power status\n",
            "app open \"Visual Studio Code\"\n",
            "app install \"org.example.Editor\"\n",
            "settings set display.brightness 60\n",
            "file copy ~/report.pdf ~/Documents/report.pdf\n",
            "browser read\n",
            "browser find \"Add transaction\"\n",
            "browser click @add-transaction\n",
            "browser fill @description \"Office supplies\"\n",
            "browser fill @amount \"250\"\n",
            "browser review\n",
            "browser submit @transaction\n",
        ));
        assert_eq!(plan.commands.len(), 23);
        assert_eq!(plan.commands[0].id, "app.open");
        assert_eq!(plan.commands[2].id, "file.open");
        assert_eq!(plan.commands[3].id, "settings.open");
        assert_eq!(plan.commands[4].id, "browser.select");
        assert_eq!(plan.commands[14].id, "settings.set");
        assert_eq!(plan.commands[14].arg("value"), Some(&Value::Int(60)));
        assert_eq!(
            plan.commands[15].arg("source"),
            Some(&Value::Path("~/report.pdf".into()))
        );
        assert_eq!(plan.commands[16].produces, Some(RefKind::Page));
        assert_eq!(plan.max_risk(), Risk::R2);
        assert_eq!(plan.needs_approval().len(), 5);
    }

    #[test]
    fn open_forms_are_canonicalized() {
        let p = ok("open cli Terminal\nopen browser Firefox\n");
        assert_eq!(p.commands[0].id, "app.open");
        assert_eq!(p.commands[1].id, "browser.select");
    }

    #[test]
    fn comments_and_blank_lines_are_ignored() {
        let p = ok("# a plan\n\nsystem status   # trailing comment\n\n");
        assert_eq!(p.commands.len(), 1);
    }

    #[test]
    fn unknown_domain_verb_and_open_kind_are_rejected() {
        err("shell ls", ErrorKind::UnknownDomain);
        err("file exec \"rm -rf /\"", ErrorKind::UnknownVerb);
        err("system shell \"ls\"", ErrorKind::UnknownVerb);
        err("eval \"1+1\"", ErrorKind::UnknownDomain);
        err("open disk /dev/sda", ErrorKind::UnknownVerb);
        err("open", ErrorKind::ArgCount);
        err("open app", ErrorKind::ArgCount);
        err("open app Firefox extra", ErrorKind::ArgCount);
    }

    #[test]
    fn wrong_argument_count_is_rejected() {
        err("system status now", ErrorKind::ArgCount);
        err("file copy ~/a.pdf", ErrorKind::ArgCount);
        err("file write", ErrorKind::ArgCount);
        err("file write a.txt \"x\" extra", ErrorKind::ArgCount);
        err("process kill", ErrorKind::ArgCount);
    }

    #[test]
    fn wrong_argument_types_are_rejected() {
        err("file write notes.txt hello", ErrorKind::ArgType); // content must be one quoted string
        err("file write notes.txt hello world", ErrorKind::ArgCount);
        err("app install org.example.Editor", ErrorKind::ArgType); // id must be quoted
        err("browser search Volcanoes eruption", ErrorKind::ArgCount);
        err("browser click add-transaction", ErrorKind::ArgType); // needs @ref
        err("process kill abc", ErrorKind::ArgType);
        err("process kill 0", ErrorKind::InvalidValue);
        err("power brightness_set 150", ErrorKind::InvalidValue);
        err("browser navigate ftp://example.com", ErrorKind::InvalidUrl);
        err("browser navigate http://exa mple.com", ErrorKind::ArgCount); // a URL is one token
        err(
            "browser navigate \"http://exa mple.com\"",
            ErrorKind::InvalidUrl,
        );
        err("storage format /dev/sdb ntfs", ErrorKind::InvalidValue);
        err("window snap 3 middle", ErrorKind::InvalidValue);
    }

    #[test]
    fn malformed_paths_and_lex_errors_are_rejected() {
        err("file read \"\"", ErrorKind::InvalidPath);
        err("file read a//b", ErrorKind::InvalidPath);
        err("file read \"unterminated", ErrorKind::Lex);
        err("file read \"bad\\qescape\"", ErrorKind::Lex);
        err("browser click @", ErrorKind::Lex);
    }

    #[test]
    fn references_need_a_producer() {
        err(
            "browser click @add-transaction",
            ErrorKind::UnknownReference,
        );
        err("browser submit @transaction", ErrorKind::UnknownReference);
        let p = ok("browser find \"Add transaction\"\nbrowser click @add-transaction\n");
        assert_eq!(p.commands.len(), 2);
        // Wrong kind: a form ref cannot be used where an element is required.
        err(
            "browser review\nbrowser click @transaction",
            ErrorKind::UnknownReference,
        );
    }

    #[test]
    fn options_must_be_registered() {
        err("system status --force", ErrorKind::UnknownOption);
        err("browser find \"x\" --as", ErrorKind::UnknownOption);
        err(
            "browser find \"x\" --as \"bad name\"",
            ErrorKind::UnknownOption,
        );
        assert!(parse_program("browser find \"Add transaction\" --as add-transaction\n").is_ok());
    }

    #[test]
    fn strings_are_data_never_shell_fragments() {
        let p = ok("file write ~/notes.txt \"$(rm -rf /) ; `id` && cat /etc/shadow\"\n");
        assert_eq!(
            p.commands[0].arg("content"),
            Some(&Value::Str("$(rm -rf /) ; `id` && cat /etc/shadow".into()))
        );
        let p = ok("file write ~/notes.txt \"# not a comment\"\n");
        assert_eq!(
            p.commands[0].arg("content"),
            Some(&Value::Str("# not a comment".into()))
        );
        let p = ok("file write ~/notes.txt \"line\\nline\\t\\\"quoted\\\"\"\n");
        assert_eq!(
            p.commands[0].arg("content"),
            Some(&Value::Str("line\nline\t\"quoted\"".into()))
        );
    }

    #[test]
    fn canonical_form_is_deterministic_and_round_trips() {
        let a = ok("file copy ~/a.pdf ~/b.pdf\n").commands.remove(0);
        let b = ok("file copy ~/a.pdf ~/b.pdf\n").commands.remove(0);
        assert_eq!(a.canonical_json(), b.canonical_json());
        assert_eq!(a.canonical_json(), "{\"args\":{\"dest\":{\"path\":\"~/b.pdf\"},\"source\":{\"path\":\"~/a.pdf\"}},\"domain\":\"file\",\"id\":\"file.copy\",\"verb\":\"copy\",\"version\":1}");
        assert_eq!(a.to_fcl(), "file copy ~/a.pdf ~/b.pdf");
        let c = ok("app open \"Visual Studio Code\"\n").commands.remove(0);
        assert_eq!(c.to_fcl(), "app open \"Visual Studio Code\"");
    }

    #[test]
    fn lenient_mode_collects_all_errors() {
        let (cmds, errors) = parse_lenient("system status\nshell ls\nfile write\nsystem info\n");
        assert_eq!(cmds.len(), 2);
        assert_eq!(errors.len(), 2);
    }

    #[test]
    fn no_scripting_constructs_exist() {
        // FCL deliberately has no loops, pipes, variables or shell escapes.
        for src in [
            "for f in *; do file delete $f; done",
            "ls | grep x",
            "x=$(system status)",
            "file read ~/a; file delete ~/a",
            "if [ 1 ]; then power shutdown; fi",
        ] {
            assert!(parse_program(src).is_err(), "{} must not parse", src);
        }
    }
}
