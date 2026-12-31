//! File adapter: user-visible file operations, scoped to the acting user's
//! home directory. Paths are resolved canonically (following symlinks) and
//! must remain inside the scope; writes are atomic (temp file + rename) and
//! size-bounded. Every argument is validated again here, independent of the
//! parser and broker (defence in depth).

use crate::{Adapter, AdapterError, ExecCtx, Outcome};
use async_trait::async_trait;
use fcl::{Command, Value};
use serde_json::json;
use std::path::{Component, Path, PathBuf};

const MAX_READ_BYTES: u64 = 1 << 20; // 1 MiB of text
const MAX_WRITE_BYTES: usize = 1 << 20;
const MAX_LIST_ENTRIES: usize = 5_000;
const MAX_SEARCH_HITS: usize = 200;

pub struct FileAdapter;

/// Resolve an FCL path token against the user's home and verify it stays inside.
pub fn resolve_scoped(raw: &str, home: &Path) -> Result<PathBuf, AdapterError> {
    resolve_scoped_opt(raw, home, true)
}

/// `follow_final = false` keeps a final symlink as the target itself (so it
/// can be deleted or renamed without touching what it points at).
pub fn resolve_scoped_opt(
    raw: &str,
    home: &Path,
    follow_final: bool,
) -> Result<PathBuf, AdapterError> {
    if raw.is_empty() || raw.contains('\0') {
        return Err(AdapterError::denied("empty or NUL-containing path"));
    }
    let expanded: PathBuf = if raw == "~" {
        home.to_path_buf()
    } else if let Some(rest) = raw.strip_prefix("~/") {
        home.join(rest)
    } else if raw.starts_with('/') {
        PathBuf::from(raw)
    } else {
        home.join(raw)
    };
    // Lexical normalisation first so `..` cannot escape before canonicalisation.
    let mut norm = PathBuf::new();
    for c in expanded.components() {
        match c {
            Component::ParentDir => {
                if !norm.pop() {
                    return Err(AdapterError::denied(
                        "path escapes the user's home directory",
                    ));
                }
            }
            Component::CurDir => {}
            other => norm.push(other.as_os_str()),
        }
    }
    // Canonicalise the existing part (follows symlinks) to catch symlink escapes.
    let (parent, leaf) = (
        norm.parent()
            .map(Path::to_path_buf)
            .unwrap_or_else(|| PathBuf::from("/")),
        norm.file_name().map(|s| s.to_os_string()),
    );
    let canon_parent = match std::fs::canonicalize(&parent) {
        Ok(p) => p,
        Err(_) => parent.clone(),
    };
    let target = match leaf {
        Some(l) => canon_parent.join(l),
        None => canon_parent.clone(),
    };
    let canon_home = std::fs::canonicalize(home).unwrap_or_else(|_| home.to_path_buf());
    if !(target == canon_home || target.starts_with(&canon_home)) {
        return Err(AdapterError::denied(
            "path escapes the user's home directory",
        ));
    }
    // If the final component exists and is a symlink, make sure it resolves inside too.
    if follow_final {
        if let Ok(real) = std::fs::canonicalize(&target) {
            if !(real == canon_home || real.starts_with(&canon_home)) {
                return Err(AdapterError::denied(
                    "symlink escapes the user's home directory",
                ));
            }
            return Ok(real);
        }
    }
    Ok(target)
}

fn display_path(p: &Path, home: &Path) -> String {
    match p.strip_prefix(home) {
        Ok(rel) if rel.as_os_str().is_empty() => "~".to_string(),
        Ok(rel) => format!("~/{}", rel.to_string_lossy()),
        _ => p.to_string_lossy().to_string(),
    }
}

fn metadata_json(p: &Path, home: &Path) -> serde_json::Value {
    match std::fs::symlink_metadata(p) {
        Ok(m) => {
            let kind = if m.file_type().is_symlink() {
                "symlink"
            } else if m.is_dir() {
                "directory"
            } else if m.is_file() {
                "file"
            } else {
                "other"
            };
            json!({
                "path": display_path(p, home),
                "kind": kind,
                "size_bytes": if m.is_dir() { serde_json::Value::Null } else { json!(m.len()) },
                "modified_unix": m.modified().ok().and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok()).map(|d| d.as_secs()),
                "readonly": m.permissions().readonly(),
            })
        }
        Err(e) => json!({"path": display_path(p, home), "error": e.to_string()}),
    }
}

/// Iterative, depth-limited search that never follows symlinks out of scope.
fn walk(root: &Path, home: &Path, query: &str, hits: &mut Vec<serde_json::Value>) {
    let ch = std::fs::canonicalize(home).unwrap_or_else(|_| home.to_path_buf());
    let mut stack: Vec<(PathBuf, u32)> = vec![(root.to_path_buf(), 0)];
    while let Some((dir, depth)) = stack.pop() {
        if depth > 8 || hits.len() >= MAX_SEARCH_HITS {
            continue;
        }
        let Ok(rd) = std::fs::read_dir(&dir) else {
            continue;
        };
        for e in rd.flatten() {
            if hits.len() >= MAX_SEARCH_HITS {
                return;
            }
            let p = e.path();
            let name = e.file_name().to_string_lossy().to_string();
            if name.starts_with('.') {
                continue; // skip hidden state (includes AI memory, credentials)
            }
            let q = query.to_lowercase();
            let is_dir = p.is_dir();
            if name.to_lowercase().contains(&q) {
                hits.push(json!({"path": display_path(&p, home), "match": "name", "kind": if is_dir { "directory" } else { "file" }}));
            } else if !is_dir {
                if let Ok(meta) = e.metadata() {
                    if meta.len() <= 256 * 1024 {
                        if let Ok(text) = std::fs::read_to_string(&p) {
                            if let Some(line) =
                                text.lines().position(|l| l.to_lowercase().contains(&q))
                            {
                                hits.push(json!({"path": display_path(&p, home), "match": "content", "line": line + 1}));
                            }
                        }
                    }
                }
            }
            if is_dir {
                if let Ok(real) = std::fs::canonicalize(&p) {
                    if real.starts_with(&ch) {
                        stack.push((p, depth + 1));
                    }
                }
            }
        }
    }
}

#[async_trait]
impl Adapter for FileAdapter {
    fn name(&self) -> &'static str {
        "file"
    }

    async fn execute(&self, cmd: &Command, ctx: &ExecCtx) -> Result<Outcome, AdapterError> {
        let home = ctx.home.clone();
        let no_follow = matches!(cmd.verb.as_str(), "delete" | "move" | "info");
        let path_arg = |name: &str| -> Result<PathBuf, AdapterError> {
            match cmd.arg(name) {
                Some(Value::Path(p)) => resolve_scoped_opt(p, &home, !no_follow),
                _ => Err(AdapterError::denied(format!(
                    "argument {} must be a path",
                    name
                ))),
            }
        };
        match cmd.verb.as_str() {
            "list" => {
                let dir = path_arg("path")?;
                let meta = tokio::fs::metadata(&dir).await.map_err(|e| {
                    AdapterError::failed(format!("{}: {}", display_path(&dir, &home), e))
                })?;
                if !meta.is_dir() {
                    return Err(AdapterError::failed(format!(
                        "{} is not a directory",
                        display_path(&dir, &home)
                    )));
                }
                let mut rd = tokio::fs::read_dir(&dir)
                    .await
                    .map_err(|e| AdapterError::failed(e.to_string()))?;
                let mut entries = Vec::new();
                while let Some(e) = rd
                    .next_entry()
                    .await
                    .map_err(|e| AdapterError::failed(e.to_string()))?
                {
                    if entries.len() >= MAX_LIST_ENTRIES {
                        break;
                    }
                    let p = e.path();
                    let name = e.file_name().to_string_lossy().to_string();
                    let m = tokio::fs::symlink_metadata(&p).await.ok();
                    let kind = m
                        .as_ref()
                        .map(|m| {
                            if m.file_type().is_symlink() {
                                "symlink"
                            } else if m.is_dir() {
                                "directory"
                            } else {
                                "file"
                            }
                        })
                        .unwrap_or("file");
                    entries.push(json!({
                        "name": name,
                        "path": display_path(&p, &home),
                        "kind": kind,
                        "size_bytes": m.as_ref().filter(|m| m.is_file()).map(|m| m.len()),
                        "modified_unix": m.as_ref().and_then(|m| m.modified().ok()).and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok()).map(|d| d.as_secs()),
                    }));
                }
                entries.sort_by(|a, b| a["name"].as_str().cmp(&b["name"].as_str()));
                Ok(Outcome::new(
                    format!("{} entries in {}", entries.len(), display_path(&dir, &home)),
                    json!({"path": display_path(&dir, &home), "entries": entries}),
                ))
            }
            "read" => {
                let p = path_arg("path")?;
                let meta = tokio::fs::metadata(&p).await.map_err(|e| {
                    AdapterError::failed(format!("{}: {}", display_path(&p, &home), e))
                })?;
                if meta.is_dir() {
                    return Err(AdapterError::failed(format!(
                        "{} is a directory",
                        display_path(&p, &home)
                    )));
                }
                if meta.len() > MAX_READ_BYTES {
                    return Err(AdapterError::unsupported(format!(
                        "file is {} bytes; the read limit is {} bytes",
                        meta.len(),
                        MAX_READ_BYTES
                    )));
                }
                let bytes = tokio::fs::read(&p)
                    .await
                    .map_err(|e| AdapterError::failed(e.to_string()))?;
                let text = String::from_utf8_lossy(&bytes);
                if text.bytes().any(|b| b == 0) {
                    return Err(AdapterError::unsupported(
                        "binary files cannot be read as text",
                    ));
                }
                Ok(Outcome::new(
                    format!(
                        "read {} bytes from {}",
                        bytes.len(),
                        display_path(&p, &home)
                    ),
                    json!({"path": display_path(&p, &home), "size_bytes": bytes.len(), "content": text}),
                ))
            }
            "write" => {
                let p = path_arg("path")?;
                let content = match cmd.arg("content") {
                    Some(Value::Str(s)) => s.clone(),
                    _ => return Err(AdapterError::denied("content must be a quoted string")),
                };
                if content.len() > MAX_WRITE_BYTES {
                    return Err(AdapterError::unsupported(format!(
                        "content is {} bytes; the write limit is {} bytes",
                        content.len(),
                        MAX_WRITE_BYTES
                    )));
                }
                if let Some(parent) = p.parent() {
                    if !parent.exists() {
                        return Err(AdapterError::failed(format!(
                            "parent directory does not exist: {}",
                            display_path(parent, &home)
                        )));
                    }
                }
                let existed = p.exists();
                let tmp = p.with_extension(format!("fenestra-{}.tmp", std::process::id()));
                tokio::fs::write(&tmp, content.as_bytes())
                    .await
                    .map_err(|e| AdapterError::failed(e.to_string()))?;
                if let Err(e) = tokio::fs::rename(&tmp, &p).await {
                    let _ = tokio::fs::remove_file(&tmp).await;
                    return Err(AdapterError::failed(e.to_string()));
                }
                Ok(Outcome::new(
                    format!(
                        "{} {} ({} bytes)",
                        if existed { "overwrote" } else { "created" },
                        display_path(&p, &home),
                        content.len()
                    ),
                    json!({"path": display_path(&p, &home), "size_bytes": content.len(), "created": !existed}),
                ))
            }
            "mkdir" => {
                let p = path_arg("path")?;
                if p.exists() {
                    return Err(AdapterError::failed(format!(
                        "{} already exists",
                        display_path(&p, &home)
                    )));
                }
                tokio::fs::create_dir_all(&p)
                    .await
                    .map_err(|e| AdapterError::failed(e.to_string()))?;
                Ok(Outcome::new(
                    format!("created directory {}", display_path(&p, &home)),
                    json!({"path": display_path(&p, &home)}),
                ))
            }
            "copy" | "move" => {
                let src = path_arg("source")?;
                let dst = path_arg("dest")?;
                if !src.exists() {
                    return Err(AdapterError::failed(format!(
                        "{} does not exist",
                        display_path(&src, &home)
                    )));
                }
                if src == dst {
                    return Err(AdapterError::failed("source and destination are the same"));
                }
                // A directory cannot be copied/moved into itself.
                if src.is_dir() && dst.starts_with(&src) {
                    return Err(AdapterError::denied(
                        "destination is inside the source directory",
                    ));
                }
                let target = if dst.is_dir() {
                    dst.join(src.file_name().unwrap_or_default())
                } else {
                    dst.clone()
                };
                if target.exists() {
                    return Err(AdapterError::failed(format!(
                        "{} already exists",
                        display_path(&target, &home)
                    )));
                }
                if cmd.verb == "copy" {
                    copy_recursive(&src, &target)?;
                    Ok(Outcome::new(
                        format!(
                            "copied {} to {}",
                            display_path(&src, &home),
                            display_path(&target, &home)
                        ),
                        json!({"source": display_path(&src, &home), "dest": display_path(&target, &home)}),
                    ))
                } else {
                    tokio::fs::rename(&src, &target)
                        .await
                        .map_err(|e| AdapterError::failed(e.to_string()))?;
                    Ok(Outcome::new(
                        format!(
                            "moved {} to {}",
                            display_path(&src, &home),
                            display_path(&target, &home)
                        ),
                        json!({"source": display_path(&src, &home), "dest": display_path(&target, &home)}),
                    ))
                }
            }
            "delete" => {
                let p = path_arg("path")?;
                let home_c = std::fs::canonicalize(&home).unwrap_or_else(|_| home.clone());
                if p == home_c {
                    return Err(AdapterError::denied(
                        "refusing to delete the user's home directory",
                    ));
                }
                if !p.exists() {
                    return Err(AdapterError::failed(format!(
                        "{} does not exist",
                        display_path(&p, &home)
                    )));
                }
                if p.is_dir() {
                    tokio::fs::remove_dir_all(&p)
                        .await
                        .map_err(|e| AdapterError::failed(e.to_string()))?;
                } else {
                    tokio::fs::remove_file(&p)
                        .await
                        .map_err(|e| AdapterError::failed(e.to_string()))?;
                }
                Ok(Outcome::new(
                    format!("deleted {}", display_path(&p, &home)),
                    json!({"path": display_path(&p, &home)}),
                ))
            }
            "search" => {
                let dir = path_arg("path")?;
                let q = match cmd.arg("query") {
                    Some(Value::Str(s)) => s.clone(),
                    _ => return Err(AdapterError::denied("query must be a quoted string")),
                };
                if q.is_empty() {
                    return Err(AdapterError::denied("query must not be empty"));
                }
                let mut hits = Vec::new();
                walk(&dir, &home, &q, &mut hits);
                Ok(Outcome::new(
                    format!(
                        "{} match(es) for {:?} under {}",
                        hits.len(),
                        q,
                        display_path(&dir, &home)
                    ),
                    json!({"path": display_path(&dir, &home), "query": q, "hits": hits}),
                ))
            }
            "info" => {
                let p = path_arg("path")?;
                Ok(Outcome::new(
                    format!("metadata for {}", display_path(&p, &home)),
                    metadata_json(&p, &home),
                ))
            }
            "open" => {
                let p = path_arg("path")?;
                if !p.exists() {
                    return Err(AdapterError::failed(format!(
                        "{} does not exist",
                        display_path(&p, &home)
                    )));
                }
                // Use the desktop's file-opener if one is installed; otherwise say so.
                let opener = crate::first_available(&["xdg-open", "gio", "kioclient", "kde-open"]);
                match opener {
                    Some(bin) => {
                        let out =
                            crate::run_fixed(&[&bin, &p.to_string_lossy()], Some(ctx.uid)).await?;
                        if out.status.success() {
                            Ok(Outcome::new(
                                format!("opened {} with {}", display_path(&p, &home), bin),
                                json!({"path": display_path(&p, &home), "opener": bin}),
                            ))
                        } else {
                            Err(AdapterError::failed(format!(
                                "{} could not open the file: {}",
                                bin,
                                crate::output_text(&out)
                            )))
                        }
                    }
                    None => Err(AdapterError::unsupported(
                        "no desktop file-opener is installed on this system",
                    )),
                }
            }
            other => Err(AdapterError::unsupported(format!(
                "file adapter does not implement '{}'",
                other
            ))),
        }
    }
}

fn copy_recursive(src: &Path, dst: &Path) -> Result<(), AdapterError> {
    if src.is_dir() {
        std::fs::create_dir_all(dst).map_err(|e| AdapterError::failed(e.to_string()))?;
        for e in std::fs::read_dir(src)
            .map_err(|e| AdapterError::failed(e.to_string()))?
            .flatten()
        {
            copy_recursive(&e.path(), &dst.join(e.file_name()))?;
        }
        Ok(())
    } else if src.is_symlink() {
        let target = std::fs::read_link(src).map_err(|e| AdapterError::failed(e.to_string()))?;
        #[cfg(unix)]
        std::os::unix::fs::symlink(&target, dst)
            .map_err(|e| AdapterError::failed(e.to_string()))?;
        Ok(())
    } else {
        std::fs::copy(src, dst).map_err(|e| AdapterError::failed(e.to_string()))?;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use fcl::parse_program;

    fn temp_home() -> PathBuf {
        let d = std::env::temp_dir().join(format!(
            "fcl-file-test-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        std::fs::create_dir_all(&d).unwrap();
        d
    }
    async fn run(src: &str, home: &Path) -> (Result<Outcome, AdapterError>, fcl::Command) {
        let cmd = parse_program(src).unwrap().commands.remove(0);
        let ctx = ExecCtx {
            uid: unsafe { libc::getuid() },
            home: home.to_path_buf(),
            scope: format!("user:{}", unsafe { libc::getuid() }),
            handles: std::sync::Arc::new(fcl_broker::Handles::new()),
            now: 0,
            deadline: Default::default(),
            helper: None,
            resolved: Default::default(),
            approval_nonce: None,
        };
        let r = FileAdapter.execute(&cmd, &ctx).await;
        (r, cmd)
    }
    fn summary(r: &(Result<Outcome, AdapterError>, fcl::Command)) -> String {
        match &r.0 {
            Ok(o) => o.summary.clone(),
            Err(e) => e.to_string(),
        }
    }

    #[tokio::test]
    async fn create_read_update_delete_lifecycle() {
        let home = temp_home();
        std::fs::create_dir_all(home.join("Documents")).unwrap();
        // Writes never create parent directories implicitly.
        let w = run("file write ~/Missing/notes.txt \"x\"", &home).await;
        assert!(matches!(w.0, Err(AdapterError::Failed { .. })));
        let w = run(
            "file write ~/Documents/notes.txt \"first line\\nsecond line\\n\"",
            &home,
        )
        .await;
        assert_eq!(summary(&w), "created ~/Documents/notes.txt (23 bytes)");
        let r = run("file read ~/Documents/notes.txt", &home).await;
        assert_eq!(r.0.unwrap().data["content"], "first line\nsecond line\n");
        let w = run("file write ~/Documents/notes.txt \"updated\"", &home).await;
        assert_eq!(summary(&w), "overwrote ~/Documents/notes.txt (7 bytes)");
        let l = run("file list ~/Documents", &home).await;
        assert_eq!(l.0.unwrap().data["entries"][0]["name"], "notes.txt");
        let c = run(
            "file copy ~/Documents/notes.txt ~/Documents/copy.txt",
            &home,
        )
        .await;
        assert!(c.0.is_ok());
        assert_eq!(
            std::fs::read_to_string(home.join("Documents/copy.txt")).unwrap(),
            "updated"
        );
        let m = run(
            "file move ~/Documents/copy.txt ~/Documents/moved.txt",
            &home,
        )
        .await;
        assert!(m.0.is_ok());
        assert!(home.join("Documents/moved.txt").exists());
        let d = run("file delete ~/Documents/moved.txt", &home).await;
        assert_eq!(summary(&d), "deleted ~/Documents/moved.txt");
        assert!(!home.join("Documents/moved.txt").exists());
    }

    #[tokio::test]
    async fn path_traversal_and_symlink_escapes_are_denied() {
        let home = temp_home();
        std::fs::create_dir_all(home.join("Documents")).unwrap();
        for bad in [
            "file read ~/.fcl/../../etc/passwd",
            "file read ~/../etc/shadow",
            "file delete ~",
            "file read /etc/passwd",
            "file write /tmp/x \"y\"",
        ] {
            let r = run(bad, &home).await;
            assert!(
                matches!(r.0, Err(AdapterError::Denied { .. })),
                "{} -> {}",
                bad,
                summary(&r)
            );
        }
        // Symlink pointing outside the home.
        #[cfg(unix)]
        {
            std::os::unix::fs::symlink("/etc/passwd", home.join("Documents/link")).unwrap();
            let r = run("file read ~/Documents/link", &home).await;
            assert!(
                matches!(r.0, Err(AdapterError::Denied { .. })),
                "{}",
                summary(&r)
            );
            let r = run("file delete ~/Documents/link", &home).await;
            // Deleting the symlink itself is allowed (it does not touch the target)...
            assert!(r.0.is_ok());
            assert!(std::path::Path::new("/etc/passwd").exists());
        }
    }

    #[tokio::test]
    async fn directory_operations_and_search() {
        let home = temp_home();
        let m = run("file mkdir ~/Projects", &home).await;
        assert!(m.0.is_ok());
        let w = run("file write ~/Projects/a.txt \"hello volcano\"", &home).await;
        assert!(w.0.is_ok());
        let w = run("file write ~/Projects/b.txt \"other\"", &home).await;
        assert!(w.0.is_ok());
        let s = run("file search ~/Projects \"volcano\"", &home).await;
        let s = s.0.unwrap();
        assert_eq!(s.data["hits"][0]["path"], "~/Projects/a.txt");
        assert_eq!(s.data["hits"][0]["line"], 1);
        let s = run("file search ~/Projects \"b.txt\"", &home).await;
        assert_eq!(s.0.unwrap().data["hits"][0]["match"], "name");
        let i = run("file info ~/Projects/a.txt", &home).await;
        assert_eq!(i.0.unwrap().data["kind"], "file");
        let e = run("file mkdir ~/Projects", &home).await;
        assert!(matches!(e.0, Err(AdapterError::Failed { .. })));
    }

    #[tokio::test]
    async fn missing_and_oversized_files_report_truthfully() {
        let home = temp_home();
        let r = run("file read ~/nope.txt", &home).await;
        assert!(matches!(r.0, Err(AdapterError::Failed { .. })));
        let r = run("file open ~/nope.txt", &home).await;
        assert!(matches!(r.0, Err(AdapterError::Failed { .. })));
        std::fs::write(home.join("bin.dat"), vec![0u8; 10]).unwrap();
        let r = run("file read ~/bin.dat", &home).await;
        assert!(matches!(r.0, Err(AdapterError::Unsupported { .. })));
    }
}
