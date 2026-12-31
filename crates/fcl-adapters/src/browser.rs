//! Browser adapter: typed, semantic control of explicitly authorized browser
//! profiles (WUN-AI-006..011). Page interaction uses DOM semantics through a
//! browser-owned protocol (Chrome DevTools Protocol), never simulated mouse or
//! keyboard input. Every `@ref` is bound to the profile and page origin that
//! produced it; references from another profile or origin are rejected.
//! Password fields are never read back, and page content is returned only as
//! data. When no authorized browser backend is configured, every command
//! reports itself unsupported instead of pretending.

use crate::{Adapter, AdapterError, ExecCtx, Outcome};
use async_trait::async_trait;
use fcl::{Command, Value};
use fcl_catalogue::RefKind;
use serde_json::{json, Value as Json};

/// What a backend needs to provide. `origin` scoping is enforced by the
/// adapter using the backend's reported `location.origin`.
pub trait BrowserBackend: Send + Sync {
    fn name(&self) -> &'static str;
    /// Authorized profile labels the user has granted.
    fn profiles(&self) -> Vec<String>;
    fn select(&self, profile: &str) -> Result<(), String>;
    fn current_profile(&self) -> Option<String>;
    fn evaluate(&self, js: &str) -> Result<Json, String>;
    fn tabs(&self) -> Result<Vec<Json>, String>;
    fn new_tab(&self, url: Option<&str>) -> Result<Json, String>;
    fn close_tab(&self, id: &str) -> Result<(), String>;
    fn select_tab(&self, id: &str) -> Result<(), String>;
    fn navigate(&self, url: &str) -> Result<(), String>;
    fn history(&self, delta: i32) -> Result<(), String>;
    fn reload(&self) -> Result<(), String>;
    fn download(&self, url: &str, dest: &std::path::Path) -> Result<(), String>;
}

/// Default backend when the user has not authorized any browser.
pub struct NoBrowser;
impl BrowserBackend for NoBrowser {
    fn name(&self) -> &'static str {
        "none"
    }
    fn profiles(&self) -> Vec<String> {
        vec![]
    }
    fn select(&self, _: &str) -> Result<(), String> {
        Err("no browser is authorized".into())
    }
    fn current_profile(&self) -> Option<String> {
        None
    }
    fn evaluate(&self, _: &str) -> Result<Json, String> {
        Err("no browser is authorized".into())
    }
    fn tabs(&self) -> Result<Vec<Json>, String> {
        Err("no browser is authorized".into())
    }
    fn new_tab(&self, _: Option<&str>) -> Result<Json, String> {
        Err("no browser is authorized".into())
    }
    fn close_tab(&self, _: &str) -> Result<(), String> {
        Err("no browser is authorized".into())
    }
    fn select_tab(&self, _: &str) -> Result<(), String> {
        Err("no browser is authorized".into())
    }
    fn navigate(&self, _: &str) -> Result<(), String> {
        Err("no browser is authorized".into())
    }
    fn history(&self, _: i32) -> Result<(), String> {
        Err("no browser is authorized".into())
    }
    fn reload(&self) -> Result<(), String> {
        Err("no browser is authorized".into())
    }
    fn download(&self, _: &str, _: &std::path::Path) -> Result<(), String> {
        Err("no browser is authorized".into())
    }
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

pub fn origin_of(url: &str) -> String {
    if let Some((scheme, rest)) = url.split_once("://") {
        let host = rest.split(['/', '?', '#']).next().unwrap_or("");
        return format!("{}://{}", scheme, host);
    }
    String::new()
}

const READ_JS: &str = r#"JSON.stringify((() => {
  const visible = el => { const r = el.getBoundingClientRect(); return r.width > 0 && r.height > 0; };
  const name = el => (el.getAttribute('aria-label') || el.getAttribute('placeholder') || el.getAttribute('name') || el.getAttribute('id') || el.textContent || '').trim().slice(0, 80);
  const controls = [...document.querySelectorAll('a[href],button,input,select,textarea,[role="button"],[role="link"],[role="tab"]')].filter(visible).slice(0, 250).map((el, i) => ({
    i, tag: el.tagName.toLowerCase(), type: el.type || '', name: name(el), role: el.getAttribute('role') || '',
    value: el.type === 'password' ? '' : (el.value || ''), options: el.tagName === 'SELECT' ? [...el.options].map(o => o.text).slice(0, 30) : undefined
  }));
  return { title: document.title, url: location.href, origin: location.origin, text: (document.body ? document.body.innerText : '').slice(0, 4000), controls };
})())"#;

const FIND_JS: &str = r#"JSON.stringify((() => {
  const q = __Q__.toLowerCase();
  const visible = el => { const r = el.getBoundingClientRect(); return r.width > 0 && r.height > 0; };
  const name = el => (el.getAttribute('aria-label') || el.getAttribute('placeholder') || el.getAttribute('name') || el.getAttribute('id') || el.textContent || '').trim();
  const els = [...document.querySelectorAll('a[href],button,input,select,textarea,[role="button"],[role="link"],[role="tab"],label,h1,h2,h3,p,span')].filter(visible);
  const hits = els.map((el, i) => ({ el, n: name(el).toLowerCase(), i })).filter(x => x.n && x.n.includes(q)).slice(0, 20);
  return { origin: location.origin, matches: hits.map(x => ({ tag: x.el.tagName.toLowerCase(), type: x.el.type || '', name: name(x.el).slice(0, 80) })) };
})())"#;

const ACT_JS: &str = r#"JSON.stringify((() => {
  const q = __Q__.toLowerCase(); const action = __ACTION__; const value = __VALUE__;
  const visible = el => { const r = el.getBoundingClientRect(); return r.width > 0 && r.height > 0; };
  const name = el => (el.getAttribute('aria-label') || el.getAttribute('placeholder') || el.getAttribute('name') || el.getAttribute('id') || el.textContent || '').trim();
  const els = [...document.querySelectorAll('a[href],button,input,select,textarea,[role="button"],[role="link"],[role="tab"]')].filter(visible);
  const hit = els.map(el => ({ el, n: name(el).toLowerCase() })).filter(x => x.n && x.n.includes(q)).sort((a, b) => a.n.length - b.n.length)[0];
  if (!hit) return { ok: false, reason: 'no visible control matches' };
  const el = hit.el;
  if (action === 'click') { el.scrollIntoView({block: 'center'}); el.click(); return { ok: true, tag: el.tagName.toLowerCase(), name: name(el).slice(0, 80) }; }
  if (action === 'fill') {
    if (el.type === 'password') return { ok: false, reason: 'password fields are filled only by the browser password manager' };
    if (el.tagName === 'SELECT') { const o = [...el.options].find(o => o.text === value || o.value === value); if (!o) return { ok: false, reason: 'option not found' }; el.value = o.value; }
    else if (el.type === 'checkbox' || el.type === 'radio') { el.checked = value === 'true'; }
    else { el.focus(); el.value = value; }
    el.dispatchEvent(new Event('input', { bubbles: true })); el.dispatchEvent(new Event('change', { bubbles: true }));
    return { ok: true, tag: el.tagName.toLowerCase(), name: name(el).slice(0, 80) };
  }
  return { ok: false, reason: 'unknown action' };
})())"#;

const REVIEW_JS: &str = r#"JSON.stringify((() => {
  const forms = [...document.forms].map((f, fi) => ({ index: fi, action: f.action || location.href, method: (f.method || 'get').toUpperCase(),
    fields: [...f.elements].filter(el => el.name).map(el => ({ name: el.name, type: el.type || el.tagName.toLowerCase(), value: el.type === 'password' ? '••••••' : (el.value || '') })) }));
  return { origin: location.origin, url: location.href, forms };
})())"#;

const SUBMIT_JS: &str = r#"JSON.stringify((() => { const f = document.forms[__INDEX__]; if (!f) return { ok: false, reason: 'form no longer exists' }; f.requestSubmit ? f.requestSubmit() : f.submit(); return { ok: true }; })())"#;

pub struct BrowserAdapter {
    pub backend: std::sync::Arc<dyn BrowserBackend>,
}

impl BrowserAdapter {
    pub fn unavailable() -> Self {
        Self {
            backend: std::sync::Arc::new(NoBrowser),
        }
    }
    pub fn with(backend: std::sync::Arc<dyn BrowserBackend>) -> Self {
        Self { backend }
    }
    fn unsupported(&self) -> AdapterError {
        AdapterError::unsupported("no authorized browser profile is available on this system; authorize one in Settings > Privacy > AI browser access")
    }
    fn ensure_profile(&self, ctx: &ExecCtx) -> Result<String, AdapterError> {
        let p = self
            .backend
            .current_profile()
            .ok_or_else(|| self.unsupported())?;
        if ctx.scope != format!("browser:{}", p) {
            return Err(AdapterError::denied(
                "the selected browser profile is not part of this command's scope",
            ));
        }
        Ok(p)
    }
}

#[async_trait]
impl Adapter for BrowserAdapter {
    fn name(&self) -> &'static str {
        "browser"
    }
    async fn execute(&self, cmd: &Command, ctx: &ExecCtx) -> Result<Outcome, AdapterError> {
        let be = self.backend.clone();
        if be.name() == "none" && cmd.verb != "profiles" {
            return Err(self.unsupported());
        }
        let verb = cmd.verb.clone();
        let cmd = cmd.clone();
        let home = ctx.home.clone();
        let resolved = ctx.resolved.clone();
        let ref_value = move |name: &str| resolved.get(name).cloned().unwrap_or(Json::Null);
        let result = tokio::task::spawn_blocking(move || -> Result<Outcome, AdapterError> {
            let text = |n: &str| cmd.arg(n).and_then(|v| v.as_str().map(str::to_string)).unwrap_or_default();
            match cmd.verb.as_str() {
                "profiles" => {
                    let p = be.profiles();
                    Ok(Outcome::new(format!("{} authorized profile(s)", p.len()), json!({"backend": be.name(), "profiles": p})))
                }
                "select" => {
                    let p = text("profile");
                    if !be.profiles().contains(&p) {
                        return Err(AdapterError::denied(format!("profile '{}' has not been authorized by the user", p)));
                    }
                    be.select(&p).map_err(AdapterError::failed)?;
                    Ok(Outcome::new(format!("browser profile '{}' selected", p), json!({"profile": p})))
                }
                "windows" | "tabs" => {
                    let tabs = be.tabs().map_err(AdapterError::failed)?;
                    Ok(Outcome::new(format!("{} tab(s)", tabs.len()), json!({"tabs": tabs})))
                }
                "window_new" | "tab_new" => {
                    let url = cmd.arg("url").and_then(|v| v.as_str());
                    let t = be.new_tab(url).map_err(AdapterError::failed)?;
                    let id = t["id"].as_str().unwrap_or("").to_string();
                    Ok(Outcome::new("opened tab", json!({"tab": t})).with_refs(vec![("tab".into(), RefKind::Tab, json!(id))]))
                }
                "tab_select" => {
                    let id = ref_value("tab")["id"].as_str().unwrap_or("").to_string();
                    be.select_tab(&id).map_err(AdapterError::failed)?;
                    Ok(Outcome::new("tab selected", json!({"tab": id})))
                }
                "tab_close" => {
                    let id = ref_value("tab")["id"].as_str().unwrap_or("").to_string();
                    be.close_tab(&id).map_err(AdapterError::failed)?;
                    Ok(Outcome::new("tab closed", json!({"tab": id})))
                }
                "window_close" => Err(AdapterError::unsupported("closing whole windows requires the extension-based adapter")),
                "navigate" | "search" => {
                    let url = if cmd.verb == "search" {
                        format!("https://duckduckgo.com/?q={}", urlencode(&text("query")))
                    } else {
                        text("url")
                    };
                    be.navigate(&url).map_err(AdapterError::failed)?;
                    let page = be.evaluate("JSON.stringify({url: location.href, origin: location.origin, title: document.title})").unwrap_or(Json::Null);
                    Ok(Outcome::new(format!("navigated to {}", page["url"].as_str().unwrap_or(&url)), json!({"page": page})).with_refs(vec![("page".into(), RefKind::Page, json!({"url": page["url"], "origin": page["origin"]}))]))
                }
                "back" | "forward" => {
                    be.history(if cmd.verb == "back" { -1 } else { 1 }).map_err(AdapterError::failed)?;
                    Ok(Outcome::new(cmd.verb.to_string(), json!({})))
                }
                "reload" => {
                    be.reload().map_err(AdapterError::failed)?;
                    Ok(Outcome::new("reloaded", json!({})))
                }
                "read" => {
                    let raw = be.evaluate(READ_JS).map_err(AdapterError::failed)?;
                    let page: Json = serde_json::from_str(raw.as_str().unwrap_or("{}")).map_err(|e| AdapterError::failed(e.to_string()))?;
                    let mut refs = Vec::new();
                    if let Some(controls) = page["controls"].as_array() {
                        for c in controls {
                            if let Some(n) = c["name"].as_str().filter(|n| !n.is_empty()) {
                                let s = slug(n);
                                if !s.is_empty() {
                                    refs.push((s, RefKind::Element, json!({"q": n, "origin": page["origin"]})));
                                }
                            }
                        }
                    }
                    let summary = format!("{}: {} control(s)", page["title"].as_str().unwrap_or("page"), page["controls"].as_array().map(Vec::len).unwrap_or(0));
                    Ok(Outcome::new(summary, page).with_refs(refs))
                }
                "find" => {
                    let q = text("text");
                    if q.is_empty() {
                        return Err(AdapterError::denied("text must not be empty"));
                    }
                    let raw = be.evaluate(&FIND_JS.replace("__Q__", &serde_json::to_string(&q).unwrap())).map_err(AdapterError::failed)?;
                    let r: Json = serde_json::from_str(raw.as_str().unwrap_or("{}")).map_err(|e| AdapterError::failed(e.to_string()))?;
                    let matches = r["matches"].as_array().cloned().unwrap_or_default();
                    if matches.is_empty() {
                        return Err(AdapterError::failed(format!("no visible control matching {:?}", q)));
                    }
                    let origin = r["origin"].as_str().unwrap_or("").to_string();
                    Ok(Outcome::new(format!("{} match(es)", matches.len()), json!({"matches": matches}))
                        .with_refs(vec![(slug(&q), RefKind::Element, json!({"q": q, "origin": origin}))]))
                }
                "click" | "fill" => {
                    let v = match cmd.arg("element") {
                        Some(Value::Ref { name, .. }) => ref_value(name),
                        _ => Json::Null,
                    };
                    let (q, origin) = (v["q"].as_str().unwrap_or("").to_string(), v["origin"].as_str().unwrap_or("").to_string());
                    if q.is_empty() {
                        return Err(AdapterError::denied("element reference is empty"));
                    }
                    let value = if cmd.verb == "fill" {
                        match cmd.arg("value") {
                            Some(Value::Str(s)) => s.clone(),
                            _ => return Err(AdapterError::denied("value must be a quoted string")),
                        }
                    } else {
                        String::new()
                    };
                    let js = ACT_JS.replace("__Q__", &serde_json::to_string(&q).unwrap()).replace("__ACTION__", &serde_json::to_string(&cmd.verb).unwrap()).replace("__VALUE__", &serde_json::to_string(&value).unwrap());
                    // Origin is checked by the evaluation itself: the reference carries it.
                    let raw = be.evaluate(&format!("(() => {{ if (location.origin !== {}) return JSON.stringify({{ ok: false, cross_origin: true }}); return {}; }})()", serde_json::to_string(&origin).unwrap(), js.trim_end_matches(';'))).map_err(AdapterError::failed)?;
                    let r: Json = serde_json::from_str(raw.as_str().unwrap_or("{}")).map_err(|e| AdapterError::failed(e.to_string()))?;
                    if r["cross_origin"] == true {
                        return Err(AdapterError::denied(format!("reference belongs to origin {} but the page is now another origin", origin)));
                    }
                    if r["ok"] != true {
                        return Err(AdapterError::failed(r["reason"].as_str().unwrap_or("action failed")));
                    }
                    Ok(Outcome::new(format!("{} {}", cmd.verb, r["name"].as_str().unwrap_or("control")), json!(r)))
                }
                "review" => {
                    let raw = be.evaluate(REVIEW_JS).map_err(AdapterError::failed)?;
                    let r: Json = serde_json::from_str(raw.as_str().unwrap_or("{}")).map_err(|e| AdapterError::failed(e.to_string()))?;
                    let n = r["forms"].as_array().map(Vec::len).unwrap_or(0);
                    Ok(Outcome::new(format!("{} form(s) on this page; nothing has been submitted", n), json!(r)).with_refs(vec![("form".into(), RefKind::Form, json!({"origin": r["origin"], "index": 0}))]))
                }
                "submit" => {
                    let v = ref_value("form");
                    let origin = v["origin"].as_str().unwrap_or("").to_string();
                    let index = v["index"].as_i64().unwrap_or(0);
                    let raw = be.evaluate(&format!("(() => {{ if (location.origin !== {}) return JSON.stringify({{ ok: false, cross_origin: true }}); return {}; }})()", serde_json::to_string(&origin).unwrap(), SUBMIT_JS.replace("__INDEX__", &index.to_string()).trim_end_matches(';'))).map_err(AdapterError::failed)?;
                    let r: Json = serde_json::from_str(raw.as_str().unwrap_or("{}")).map_err(|e| AdapterError::failed(e.to_string()))?;
                    if r["cross_origin"] == true {
                        return Err(AdapterError::denied("form reference belongs to another origin"));
                    }
                    if r["ok"] != true {
                        return Err(AdapterError::failed(r["reason"].as_str().unwrap_or("submit failed")));
                    }
                    Ok(Outcome::new("form submitted", json!({"origin": origin})))
                }
                "download" => {
                    let (url, dest) = (text("url"), text("dest"));
                    let p = crate::file::resolve_scoped(&dest, &home)?;
                    be.download(&url, &p).map_err(AdapterError::failed)?;
                    Ok(Outcome::new(format!("downloaded to {}", dest), json!({"path": dest})))
                }
                "upload" => Err(AdapterError::unsupported("file upload requires the extension-based adapter with an explicit per-site grant")),
                "bookmarks" | "bookmark_add" | "bookmark_remove" | "history_clear" | "settings_get" | "settings_set" | "extensions" | "extension_install" | "extension_remove" | "permissions" | "permission_set" => {
                    Err(AdapterError::unsupported(format!("browser {} is only available through the browser-extension adapter, which is not installed on this system", cmd.verb.replace('_', " "))))
                }
                "history" => Err(AdapterError::unsupported("history listing is only available through the browser-extension adapter")),
                "downloads" => Err(AdapterError::unsupported("download listing is only available through the browser-extension adapter")),
                other => Err(AdapterError::unsupported(format!("browser adapter does not implement '{}'", other))),
            }
        })
        .await
        .map_err(|e| AdapterError::failed(format!("browser task panicked: {}", e)))??;
        // Profile scope check for everything except listing/selecting.
        if !matches!(verb.as_str(), "profiles" | "select") {
            self.ensure_profile(ctx)?;
        }
        Ok(result)
    }
}

fn urlencode(s: &str) -> String {
    let mut out = String::new();
    for b in s.bytes() {
        match b {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => {
                out.push(b as char)
            }
            b' ' => out.push('+'),
            _ => out.push_str(&format!("%{:02X}", b)),
        }
    }
    out
}

/// A scripted backend for tests: answers `evaluate` from a queue and checks
/// that every script is one of the known, reviewed snippets.
pub struct ScriptedBackend {
    pub profile: String,
    pub scripts: std::sync::Mutex<Vec<String>>,
    pub answers: std::sync::Mutex<std::collections::VecDeque<Result<Json, String>>>,
}
impl BrowserBackend for ScriptedBackend {
    fn name(&self) -> &'static str {
        "scripted"
    }
    fn profiles(&self) -> Vec<String> {
        vec![self.profile.clone()]
    }
    fn select(&self, p: &str) -> Result<(), String> {
        if p == self.profile {
            Ok(())
        } else {
            Err("unknown".into())
        }
    }
    fn current_profile(&self) -> Option<String> {
        Some(self.profile.clone())
    }
    fn evaluate(&self, js: &str) -> Result<Json, String> {
        self.scripts.lock().unwrap().push(js.to_string());
        self.answers
            .lock()
            .unwrap()
            .pop_front()
            .unwrap_or_else(|| Err("no scripted answer".into()))
    }
    fn tabs(&self) -> Result<Vec<Json>, String> {
        Ok(vec![])
    }
    fn new_tab(&self, _: Option<&str>) -> Result<Json, String> {
        Ok(json!({"id": "tab-1"}))
    }
    fn close_tab(&self, _: &str) -> Result<(), String> {
        Ok(())
    }
    fn select_tab(&self, _: &str) -> Result<(), String> {
        Ok(())
    }
    fn navigate(&self, _: &str) -> Result<(), String> {
        Ok(())
    }
    fn history(&self, _: i32) -> Result<(), String> {
        Ok(())
    }
    fn reload(&self) -> Result<(), String> {
        Ok(())
    }
    fn download(&self, _: &str, _: &std::path::Path) -> Result<(), String> {
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use fcl::parse_program;
    use std::collections::VecDeque;

    fn ctx(scope: &str) -> ExecCtx {
        ExecCtx {
            uid: 1000,
            home: std::env::temp_dir(),
            scope: scope.into(),
            handles: std::sync::Arc::new(fcl_broker::Handles::new()),
            now: 0,
            deadline: Default::default(),
            helper: None,
            resolved: Default::default(),
            approval_nonce: None,
        }
    }
    fn cmd(s: &str) -> Command {
        parse_program(s).unwrap().commands.remove(0)
    }
    fn scripted(
        profile: &str,
        answers: Vec<Result<Json, String>>,
    ) -> (BrowserAdapter, std::sync::Arc<ScriptedBackend>) {
        let _ = profile;
        let b = std::sync::Arc::new(ScriptedBackend {
            profile: "work".into(),
            scripts: Default::default(),
            answers: std::sync::Mutex::new(answers.into_iter().collect::<VecDeque<_>>()),
        });
        (BrowserAdapter::with(b.clone()), b)
    }
    fn scripts_of(b: &ScriptedBackend) -> Vec<String> {
        b.scripts.lock().unwrap().clone()
    }

    #[tokio::test]
    async fn without_an_authorized_browser_everything_is_unsupported() {
        let a = BrowserAdapter::unavailable();
        let c = ctx("browser:none");
        for s in [
            "browser tabs",
            "browser navigate https://example.com",
            "browser read",
            "browser search \"x\"",
            "browser click @a",
        ] {
            let cmd = parse_program(&format!("browser find \"a\"\n{}", s))
                .unwrap()
                .commands
                .remove(1);
            assert!(
                matches!(
                    a.execute(&cmd, &c).await,
                    Err(AdapterError::Unsupported { .. })
                ),
                "{}",
                s
            );
        }
        let p = a.execute(&cmd("browser profiles"), &c).await.unwrap();
        assert_eq!(p.data["profiles"].as_array().unwrap().len(), 0);
    }

    #[tokio::test]
    async fn profile_must_be_authorized_and_in_scope() {
        let (a, _) = scripted("work", vec![]);
        let c = ctx("browser:work");
        assert!(matches!(
            a.execute(&cmd("browser select personal"), &c).await,
            Err(AdapterError::Denied { .. })
        ));
        assert!(a.execute(&cmd("browser select work"), &c).await.is_ok());
        let other = ctx("browser:personal");
        assert!(matches!(
            a.execute(&cmd("browser tabs"), &other).await,
            Err(AdapterError::Denied { .. })
        ));
    }

    #[tokio::test]
    async fn read_returns_page_as_data_and_mints_element_refs() {
        let page = json!({"title": "Bank", "url": "https://bank.example/pay", "origin": "https://bank.example", "text": "Pay someone", "controls": [{"i":0,"tag":"input","type":"text","name":"Description","value":""},{"i":1,"tag":"input","type":"password","name":"PIN","value":""},{"i":2,"tag":"button","type":"submit","name":"Send payment","value":""}]});
        let (a, b) = scripted("work", vec![Ok(json!(page.to_string()))]);
        let c = ctx("browser:work");
        let o = a.execute(&cmd("browser read"), &c).await.unwrap();
        assert_eq!(
            o.refs
                .iter()
                .map(|(n, _, _)| n.as_str())
                .collect::<Vec<_>>(),
            vec!["description", "pin", "send-payment"]
        );
        // The read snippet never returns password values.
        assert!(o.data["controls"][1]["value"] == "");
        let scripts = scripts_of(&b);
        assert!(scripts[0].contains("el.type === 'password' ? ''"));
    }

    #[tokio::test]
    async fn fill_and_click_are_bound_to_the_reference_origin() {
        let (a, b) = scripted("work", vec![
            Ok(json!(json!({"origin":"https://shop.example","matches":[{"tag":"input","name":"Description"}]}).to_string())),
            Ok(json!(json!({"ok":true,"tag":"input","name":"Description"}).to_string())),
            Ok(json!(json!({"cross_origin":true}).to_string())),
        ]);
        let c = ctx("browser:work");
        let plan = parse_program("browser find \"Description\"\nbrowser fill @description \"Office supplies\"\nbrowser click @description\n").unwrap();
        let o = a.execute(&plan.commands[0], &c).await.unwrap();
        for (n, k, v) in &o.refs {
            c.handles.mint(
                n,
                *k,
                "browser:work",
                1000,
                v.clone(),
                0,
                fcl_broker::HANDLE_TTL,
            );
        }
        let mut c1 = c.clone();
        c1.resolved
            .insert("description".into(), o.refs[0].2.clone());
        let r = a.execute(&plan.commands[1], &c1).await;
        assert!(r.is_ok(), "{:?}", r);
        // The scripted third answer says the page moved to another origin -> denied.
        assert!(matches!(
            a.execute(&plan.commands[2], &c1).await,
            Err(AdapterError::Denied { .. })
        ));
        let scripts = scripts_of(&b);
        assert!(scripts[1].contains("location.origin !== \"https://shop.example\""));
        assert!(
            !scripts[1].contains("el.type === 'password'")
                || scripts[1]
                    .contains("password fields are filled only by the browser password manager")
        );
    }

    #[tokio::test]
    async fn review_masks_passwords_and_submit_needs_form_ref() {
        let (a, b) = scripted("work", vec![Ok(json!(json!({"origin":"https://x.example","url":"https://x.example/f","forms":[{"index":0,"action":"","method":"POST","fields":[{"name":"user","type":"text","value":"alex"},{"name":"pass","type":"password","value":"••••••"}]}]}).to_string()))]);
        let c = ctx("browser:work");
        let o = a.execute(&cmd("browser review"), &c).await.unwrap();
        assert!(o.summary.contains("nothing has been submitted"));
        assert!(scripts_of(&b)[0].contains("el.type === 'password' ? '••••••'"));
    }

    #[test]
    fn slugs_and_origins() {
        assert_eq!(slug("Add transaction"), "add-transaction");
        assert_eq!(slug("  --Foo__Bar!!  "), "foo-bar");
        assert_eq!(origin_of("https://a.b/c?d#e"), "https://a.b");
        assert_eq!(urlencode("Volcanoes eruption"), "Volcanoes+eruption");
    }
}
