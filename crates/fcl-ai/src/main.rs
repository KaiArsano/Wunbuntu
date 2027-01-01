//! `fenestra-ai` — command-line front end for the AI control plane.
//!
//!   fenestra-ai plan "set brightness to 60"        -> FCL plan (JSON)
//!   fenestra-ai memory list|remember|edit|forget|export|purge
//!
//! The binary only *plans*; execution always goes through the broker.

use fcl_ai::{Memory, MemoryKind, PlanContext, Planner, RulePlanner};
use std::io::Read;

fn home() -> std::path::PathBuf {
    std::env::var("HOME")
        .map(std::path::PathBuf::from)
        .unwrap_or_else(|_| std::path::PathBuf::from("/"))
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0);
    match args.first().map(String::as_str) {
        Some("plan") => {
            let goal = if args.len() > 1 {
                args[1..].join(" ")
            } else {
                let mut s = String::new();
                std::io::stdin().read_to_string(&mut s).unwrap();
                s
            };
            let memory = Memory::open(home().join(".local/share/fenestra/memory")).ok();
            let ctx = PlanContext {
                preferred_browser: memory
                    .as_ref()
                    .and_then(|m| m.lookup("preferences", "preferred browser")),
                home_display: "~".into(),
            };
            let result = RulePlanner.plan(&goal, &ctx);
            println!("{}", serde_json::to_string_pretty(&result).unwrap());
            if result.plan.is_none() {
                std::process::exit(3);
            }
        }
        Some("memory") => {
            let memory = Memory::open(home().join(".local/share/fenestra/memory"))
                .expect("memory directory");
            let rest = &args[1..];
            match rest.first().map(String::as_str) {
                Some("list") => println!(
                    "{}",
                    serde_json::to_string_pretty(&memory.list_all()).unwrap()
                ),
                Some("export") => println!(
                    "{}",
                    serde_json::to_string_pretty(&memory.export()).unwrap()
                ),
                Some("purge") => println!("purged {} expired entr(ies)", memory.purge_expired(now)),
                Some("forget-all") => println!(
                    "forgot {} entr(ies)",
                    memory.forget_everything().unwrap_or(0)
                ),
                Some("remember") if rest.len() >= 4 => {
                    let kind = match rest[1].as_str() {
                        "summary" => MemoryKind::SessionSummary,
                        "suggestion" => MemoryKind::Suggestion,
                        _ => MemoryKind::Fact,
                    };
                    match memory.remember(&rest[2], kind, &rest[3..].join(" "), now, 90) {
                        Ok(e) => println!("remembered {}", e.id),
                        Err(e) => {
                            eprintln!("{}", serde_json::to_string(&e).unwrap());
                            std::process::exit(4);
                        }
                    }
                }
                Some("edit") if rest.len() >= 3 => {
                    match memory.edit(&rest[1], &rest[2..].join(" ")) {
                        Ok(()) => println!("edited"),
                        Err(e) => {
                            eprintln!("{}", serde_json::to_string(&e).unwrap());
                            std::process::exit(4);
                        }
                    }
                }
                Some("forget") if rest.len() >= 2 => match memory.forget(&rest[1]) {
                    Ok(()) => println!("forgotten"),
                    Err(e) => {
                        eprintln!("{}", serde_json::to_string(&e).unwrap());
                        std::process::exit(4);
                    }
                },
                _ => {
                    eprintln!("usage: fenestra-ai memory list|export|purge|forget-all|remember <scope> <fact|summary|suggestion> <text>|edit <id> <text>|forget <id>");
                    std::process::exit(2);
                }
            }
        }
        _ => {
            eprintln!("usage: fenestra-ai plan <goal> | fenestra-ai memory ...");
            std::process::exit(2);
        }
    }
}
