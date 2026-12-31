//! `fcl` — the Fenestra Command Language client.
//!
//!   fcl validate "<fcl text>"         parse + type-check (no execution)
//!   fcl parse <file>|-                print the canonical typed plan as JSON
//!   fcl preview "<fcl text>"          ask the broker what would happen
//!   fcl run "<fcl text>" [--yes]      execute through the broker (approvals)
//!   fcl plan "<natural language>"     compile a goal to FCL (no execution)
//!   fcl status | grants | grant <scope> [--auto-r2] | revoke [<scope>] | stop | resume
//!   fcl memory list|remember|edit|forget|export|purge|forget-all
//!   fcl catalogue [trace]             list registered commands / coverage trace
//!   fcl bench                          token-efficiency benchmark
//!
//! Multi-line plans: separate commands with ';' or newlines in the argument.

use fcl::{parse_program, Plan};
use fcl_ai::Planner;
use serde_json::{json, Value as Json};
use std::io::{BufRead, BufReader, Read, Write};
use std::os::unix::net::UnixStream;
use std::path::PathBuf;

fn socket_path() -> PathBuf {
    if let Ok(p) = std::env::var("FCL_SOCKET") {
        return PathBuf::from(p);
    }
    PathBuf::from(format!("/run/fenestra/{}/broker.sock", unsafe {
        libc::getuid()
    }))
}

fn call(method: &str, params: Json) -> Result<Json, String> {
    let mut stream = UnixStream::connect(socket_path()).map_err(|e| {
        format!(
            "cannot reach the Fenestra broker at {}: {} (is fenestra-broker@<uid> running?)",
            socket_path().display(),
            e
        )
    })?;
    let req = json!({"id": 1, "method": method, "params": params});
    writeln!(stream, "{}", req).map_err(|e| e.to_string())?;
    let mut line = String::new();
    BufReader::new(stream)
        .read_line(&mut line)
        .map_err(|e| e.to_string())?;
    let reply: Json = serde_json::from_str(&line).map_err(|e| format!("bad reply: {}", e))?;
    if reply["ok"] == true {
        Ok(reply["result"].clone())
    } else {
        Err(reply["error"]
            .as_str()
            .unwrap_or("unknown error")
            .to_string())
    }
}

fn plan_of(text: &str) -> Result<Plan, String> {
    let normalised = text.replace(";", "\n");
    let errors = fcl::validate(&normalised);
    if !errors.is_empty() {
        return Err(errors
            .iter()
            .map(|e| e.to_string())
            .collect::<Vec<_>>()
            .join("\n"));
    }
    parse_program(&normalised).map_err(|e| e.to_string())
}

fn risk_badge(risk: &str) -> &'static str {
    match risk {
        "observe" => "R0",
        "reversible" => "R1",
        "persistent/external" => "R2",
        _ => "R3",
    }
}

fn decision_text(d: &Json) -> String {
    match d["decision"].as_str().unwrap_or("") {
        "allowed" => "allowed".to_string(),
        "needs_approval" => {
            if d["os_authorization"] == true {
                "needs approval + OS auth".to_string()
            } else {
                "needs approval".to_string()
            }
        }
        "denied" => {
            let r = &d["reason"];
            let msg = if let Some(s) = r.as_str() {
                match s {
                    "stopped" => "AI control is stopped".to_string(),
                    "policy_unavailable" => "policy state unavailable".to_string(),
                    other => other.replace('_', " "),
                }
            } else if let Some(o) = r.as_object() {
                o.iter()
                    .next()
                    .map(|(k, v)| {
                        let m = match k.as_str() {
                            "missing_scope" => format!("no grant for {}", v.as_str().unwrap_or("")),
                            "stopped" => "AI control is stopped".to_string(),
                            "policy_unavailable" => "policy state unavailable".to_string(),
                            other => other.replace('_', " "),
                        };
                        m
                    })
                    .unwrap_or_default()
            } else {
                String::new()
            };
            format!("denied ({})", msg)
        }
        other => other.to_string(),
    }
}

fn print_preview(p: &Json) {
    let cmds = p["commands"].as_array().cloned().unwrap_or_default();
    println!(
        "{:<4} {:<4} {:<24} {:<34} DATA FLOW",
        "#", "TIER", "DECISION", "COMMAND"
    );
    for (i, c) in cmds.iter().enumerate() {
        let flow = c["data_flow"]
            .as_array()
            .map(|a| {
                a.iter()
                    .filter_map(|x| x.as_str())
                    .collect::<Vec<_>>()
                    .join(", ")
            })
            .unwrap_or_default();
        println!(
            "{:<4} {:<4} {:<24} {:<34} {}",
            i + 1,
            c["command"]["risk"].as_str().unwrap_or("?"),
            decision_text(&c["decision"]),
            c["fcl"].as_str().unwrap_or(""),
            flow
        );
    }
    println!(
        "max tier: {}   commands needing approval: {}",
        p["max_risk"].as_str().unwrap_or("?"),
        p["requires_approval"]
    );
}

fn print_results(r: &Json) -> bool {
    let mut ok = true;
    for res in r["results"].as_array().cloned().unwrap_or_default() {
        let state = res["state"].as_str().unwrap_or("");
        let mark = match state {
            "completed" => "OK",
            "denied" => "DENIED",
            "cancelled" => "CANCELLED",
            _ => "FAILED",
        };
        println!("[{}] {}", mark, res["fcl"].as_str().unwrap_or(""));
        if let Some(s) = res["summary"].as_str() {
            println!("      {}", s);
        }
        if state != "completed" {
            ok = false;
            if let Some(e) = res["error"].as_str() {
                println!("      error: {}", e);
            }
            if let Some(rec) = res["recovery"].as_str() {
                println!("      recovery: {}", rec);
            }
        }
        if let Some(data) = res["data"].as_object() {
            let s = serde_json::to_string_pretty(&data).unwrap_or_default();
            if s.len() > 4000 {
                println!("      data: {}…", &s[..4000]);
            } else if !s.trim().eq("{}") {
                println!("      data: {}", s);
            }
        }
    }
    ok
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let cmd = args.first().map(String::as_str).unwrap_or("help");
    let rest = &args[1..];
    let text = rest.join(" ");
    let code = match cmd {
        "validate" | "check" => match plan_of(&text) {
            Ok(p) => {
                println!("ok: {} command(s)", p.commands.len());
                0
            }
            Err(e) => {
                eprintln!("invalid FCL:\n{}", e);
                1
            }
        },
        "parse" => {
            let src = if rest.first().map(String::as_str) == Some("-") || rest.is_empty() {
                let mut s = String::new();
                std::io::stdin().read_to_string(&mut s).unwrap_or_default();
                s
            } else {
                std::fs::read_to_string(&rest[0]).unwrap_or_else(|e| {
                    eprintln!("{}", e);
                    std::process::exit(1)
                })
            };
            match plan_of(&src) {
                Ok(p) => {
                    println!("{}", serde_json::to_string_pretty(&p).unwrap());
                    0
                }
                Err(e) => {
                    eprintln!("invalid FCL:\n{}", e);
                    1
                }
            }
        }
        "preview" => match plan_of(&text)
            .map_err(|e| e.to_string())
            .and_then(|p| call("preview", json!({"plan": p})))
        {
            Ok(p) => {
                print_preview(&p);
                0
            }
            Err(e) => {
                eprintln!("{}", e);
                1
            }
        },
        "run" => {
            let yes = rest.iter().any(|a| a == "--yes" || a == "-y");
            let text = rest
                .iter()
                .filter(|a| *a != "--yes" && *a != "-y")
                .cloned()
                .collect::<Vec<_>>()
                .join(" ");
            match plan_of(&text) {
                Err(e) => {
                    eprintln!("invalid FCL:\n{}", e);
                    1
                }
                Ok(plan) => match call("preview", json!({"plan": plan})) {
                    Err(e) => {
                        eprintln!("{}", e);
                        1
                    }
                    Ok(p) => {
                        print_preview(&p);
                        let needs = p["requires_approval"].as_u64().unwrap_or(0);
                        let _ = &plan;
                        if needs > 0 && !yes {
                            eprintln!("\n{} command(s) need fresh approval. Re-run with --yes to approve exactly the commands shown above.", needs);
                            2
                        } else {
                            let approvals = match call("request_approvals", json!({"plan": plan})) {
                                Ok(a) => a["nonces"].as_array().cloned().unwrap_or_default(),
                                Err(e) => {
                                    eprintln!("{}", e);
                                    return;
                                }
                            };
                            match call("execute", json!({"plan": plan, "approvals": approvals})) {
                                Ok(r) => {
                                    println!();
                                    if print_results(&r) {
                                        0
                                    } else {
                                        1
                                    }
                                }
                                Err(e) => {
                                    eprintln!("{}", e);
                                    1
                                }
                            }
                        }
                    }
                },
            }
        }
        "plan" => {
            let mem = fcl_ai::Memory::open(
                std::env::var("HOME")
                    .map(|h| PathBuf::from(h).join(".local/share/fenestra/memory"))
                    .unwrap_or_default(),
            )
            .ok();
            let ctx = fcl_ai::PlanContext {
                preferred_browser: mem
                    .as_ref()
                    .and_then(|m| m.lookup("preferences", "preferred browser")),
                home_display: "~".into(),
            };
            let r = fcl_ai::RulePlanner.plan(&text, &ctx);
            println!("{}", serde_json::to_string_pretty(&r).unwrap());
            if r.plan.is_some() {
                0
            } else {
                3
            }
        }
        "status" => match call("status", json!({})) {
            Ok(s) => {
                println!("{}", serde_json::to_string_pretty(&s).unwrap());
                0
            }
            Err(e) => {
                eprintln!("{}", e);
                1
            }
        },
        "grants" => match call("grants", json!({})) {
            Ok(g) => {
                println!("AI control stopped: {}", g["stopped"]);
                for gr in g["grants"].as_array().cloned().unwrap_or_default() {
                    println!(
                        "  {:<22} auto-approve R2: {:<5} expires_in: {}",
                        gr["scope"].as_str().unwrap_or(""),
                        gr["auto_approve_r2"],
                        gr["expires_in"]
                    );
                }
                0
            }
            Err(e) => {
                eprintln!("{}", e);
                1
            }
        },
        "grant" => match call(
            "grant",
            json!({"scope": rest.first().cloned().unwrap_or_default(), "auto_r2": rest.iter().any(|a| a == "--auto-r2")}),
        ) {
            Ok(_) => {
                println!("granted");
                0
            }
            Err(e) => {
                eprintln!("{}", e);
                1
            }
        },
        "revoke" => match call(
            "revoke",
            json!({"scope": rest.first().cloned().unwrap_or_default()}),
        ) {
            Ok(r) => {
                println!("revoked {} grant(s)/approval(s)", r["revoked"]);
                0
            }
            Err(e) => {
                eprintln!("{}", e);
                1
            }
        },
        "stop" => match call("stop", json!({})) {
            Ok(_) => {
                println!("AI control stopped: no new commands will run.");
                0
            }
            Err(e) => {
                eprintln!("{}", e);
                1
            }
        },
        "resume" => match call("resume", json!({})) {
            Ok(_) => {
                println!("AI control resumed.");
                0
            }
            Err(e) => {
                eprintln!("{}", e);
                1
            }
        },
        "memory" => {
            let op = rest.first().map(String::as_str).unwrap_or("list");
            let params = match op {
                "remember" => {
                    json!({"op": "remember", "scope": rest.get(1).cloned().unwrap_or_default(), "kind": rest.get(2).cloned().unwrap_or_default(), "text": rest.get(3..).map(|r| r.join(" ")).unwrap_or_default()})
                }
                "edit" => {
                    json!({"op": "edit", "id": rest.get(1).cloned().unwrap_or_default(), "text": rest.get(2..).map(|r| r.join(" ")).unwrap_or_default()})
                }
                "forget" => json!({"op": "forget", "id": rest.get(1).cloned().unwrap_or_default()}),
                "forget-scope" => {
                    json!({"op": "forget_scope", "scope": rest.get(1).cloned().unwrap_or_default()})
                }
                "forget-all" => json!({"op": "forget_all"}),
                "export" => json!({"op": "export"}),
                "purge" => json!({"op": "purge"}),
                _ => json!({"op": "list"}),
            };
            match call("memory", params) {
                Ok(r) => {
                    println!("{}", serde_json::to_string_pretty(&r).unwrap());
                    0
                }
                Err(e) => {
                    eprintln!("{}", e);
                    1
                }
            }
        }
        "catalogue" => {
            if rest.first().map(String::as_str) == Some("trace") {
                for (d, cmds) in fcl_catalogue::Catalogue::trace() {
                    println!("{:<12} {:>3}  {}", d.as_str(), cmds.len(), cmds.join(", "));
                }
            } else {
                for c in fcl_catalogue::Catalogue::all() {
                    println!(
                        "{:<24} {:<2} {:<26} {}",
                        c.id,
                        risk_badge(c.risk.label()),
                        c.scopes.join(","),
                        c.summary
                    );
                }
            }
            let problems = fcl_catalogue::Catalogue::validate();
            if !problems.is_empty() {
                eprintln!("{}", problems.join("\n"));
            }
            println!(
                "{} registered commands, catalogue version {}",
                fcl_catalogue::Catalogue::all().len(),
                fcl_catalogue::Catalogue::version()
            );
            0
        }
        "bench" => bench(),
        "help" | "--help" | "-h" => {
            println!("fcl — Fenestra Command Language client\n\n{}", [
                "validate \"<fcl>\"      parse and type-check only", "parse <file>|-         print the canonical typed plan",
                "preview \"<fcl>\"       show tiers, decisions and data flow", "run \"<fcl>\" [--yes]    execute via the broker",
                "plan \"<goal>\"         natural language -> FCL (no execution)", "status | grants | grant <scope> [--auto-r2] | revoke [<scope>] | stop | resume",
                "memory list|remember|edit|forget|export|purge|forget-all", "catalogue [trace]       registered commands", "bench                   token-efficiency benchmark",
            ].join("\n"));
            0
        }
        other => {
            eprintln!("unknown command '{}'; try fcl help", other);
            2
        }
    };
    std::process::exit(code);
}

/// Token-efficiency benchmark (WUN-UI-030). Reports serialized size of FCL plans
/// against an equivalent natural-language/tool-call baseline. Token counts are
/// estimated at 4 characters per token because no model tokenizer is bundled;
/// the character counts are exact.
fn bench() -> i32 {
    let goals = [
        ("Open Firefox and search for volcanoes eruption", "open app Firefox\nopen browser Firefox\nbrowser search \"Volcanoes eruption\""),
        ("List files in Documents, then create a file notes.txt with hello, then show system status", "file list ~/Documents\nfile write ~/Documents/notes.txt \"hello\"\nsystem status"),
        ("Find the Add transaction button, fill the description with Office supplies and the amount with 250, review and submit", "browser find \"Add transaction\"\nbrowser click @add-transaction\nbrowser fill @description \"Office supplies\"\nbrowser fill @amount \"250\"\nbrowser review\nbrowser submit @form"),
    ];
    println!(
        "{:<6} {:>7} {:>7} {:>10} {:>12} {:>9}",
        "goal", "FCL ch", "NL ch", "tool-call", "FCL tok~", "saved"
    );
    let (mut f, mut t) = (0usize, 0usize);
    for (goal, fcl_text) in goals {
        let plan = parse_program(fcl_text).unwrap();
        let fcl_s = plan.to_fcl();
        let tool_calls: Vec<Json> = plan.commands.iter().map(|c| json!({"name": c.id.replace('.', "_"), "arguments": c.args.iter().map(|a| (a.name.clone(), serde_json::to_value(&a.value).unwrap())).collect::<serde_json::Map<String, Json>>()})).collect();
        let tool_s = serde_json::to_string(&json!({"tool_calls": tool_calls})).unwrap();
        let est = |s: &str| s.chars().count() / 4;
        println!(
            "{:<6} {:>7} {:>7} {:>10} {:>12} {:>8}%",
            goal.chars().take(5).collect::<String>(),
            fcl_s.chars().count(),
            goal.chars().count(),
            tool_s.chars().count(),
            est(&fcl_s),
            100 - (est(&fcl_s) * 100 / est(&tool_s).max(1))
        );
        f += est(&fcl_s);
        t += est(&tool_s);
    }
    println!("\nFCL plans: ~{} est. tokens; tool-call JSON baseline: ~{} est. tokens ({:.0}% of baseline)", f, t, (f as f64 * 100.0) / t.max(1) as f64);
    println!("Note: token counts are 4-chars/token estimates; character counts are exact. No model tokenizer was used.");
    0
}
