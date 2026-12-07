//! sigmaos-wine — SigmaOS Wine prefix manager CLI
#![forbid(unsafe_code)]
//! Backed by `sigmaos_wine::{WineArch, WineManager, WinePrefix}`.
//! Prefixes persist as JSON under `$XDG_STATE_HOME/sigmaos/wine.json`.

use serde::{Deserialize, Serialize};
use sigmaos_wine::{WineArch, WineManager, WinePrefix};
use std::env;
use std::fs;
use std::path::PathBuf;
use std::process::exit;
use std::str::FromStr;

#[derive(Serialize, Deserialize, Default)]
struct State {
    prefixes: Vec<WinePrefix>,
}

fn state_path() -> PathBuf {
    let base = env::var_os("XDG_STATE_HOME")
        .map(PathBuf::from)
        .unwrap_or_else(|| {
            let mut p = env::var_os("HOME")
                .map(PathBuf::from)
                .unwrap_or_else(|| PathBuf::from("/tmp"));
            p.push(".local/state");
            p
        });
    base.join("sigmaos/wine.json")
}

fn load() -> State {
    fs::read_to_string(state_path())
        .ok()
        .and_then(|t| serde_json::from_str::<State>(&t).ok())
        .unwrap_or_default()
}

fn save(s: &State) -> Result<(), String> {
    let path = state_path();
    if let Some(dir) = path.parent() {
        fs::create_dir_all(dir).map_err(|e| format!("cannot create {}: {e}", dir.display()))?;
    }
    let text = serde_json::to_string_pretty(s).map_err(|e| e.to_string())?;
    fs::write(&path, text).map_err(|e| format!("cannot write {}: {e}", path.display()))
}

fn manager(s: &State) -> WineManager {
    let mut m = WineManager::new();
    for p in &s.prefixes {
        m.add_prefix(p.clone()).ok();
    }
    m
}

fn parse_arch(s: &str) -> Result<WineArch, String> {
    WineArch::from_str(s).map_err(|e| e.to_string())
}

fn usage() -> ! {
    eprintln!("usage: sigmaos-wine <command> [args]");
    eprintln!("commands:");
    eprintln!("  add <name> <path> <win32|win64>");
    eprintln!("  remove <name>");
    eprintln!("  enable <name>");
    eprintln!("  disable <name>");
    eprintln!("  list");
    eprintln!("  get <name>");
    eprintln!("  env <name>                  print WINEPREFIX env for prefix");
    exit(2);
}

fn main() {
    let args: Vec<String> = env::args().skip(1).collect();
    if args.is_empty() {
        usage();
    }
    let mut state = load();
    let result: Result<(), String> = (|| {
        match args[0].as_str() {
            "add" => {
                if args.len() != 4 {
                    return Err("usage: sigmaos-wine add <name> <path> <win32|win64>".into());
                }
                let p = WinePrefix::new(&args[1], PathBuf::from(&args[2]), parse_arch(&args[3])?);
                manager(&state)
                    .add_prefix(p.clone())
                    .map_err(|e| e.to_string())?;
                state.prefixes.retain(|x| x.name != p.name);
                state.prefixes.push(p);
                save(&state)?;
                println!("prefix '{}' added", args[1]);
            }
            "remove" => {
                if args.len() != 2 {
                    return Err("usage: sigmaos-wine remove <name>".into());
                }
                manager(&state)
                    .remove_prefix(&args[1])
                    .map_err(|e| e.to_string())?;
                state.prefixes.retain(|p| p.name != args[1]);
                save(&state)?;
                println!("prefix '{}' removed", args[1]);
            }
            "enable" | "disable" => {
                if args.len() != 2 {
                    return Err(format!("usage: sigmaos-wine {} <name>", args[0]));
                }
                let p = state
                    .prefixes
                    .iter_mut()
                    .find(|p| p.name == args[1])
                    .ok_or_else(|| format!("prefix '{}' not found", args[1]))?;
                if args[0] == "enable" {
                    p.enable();
                } else {
                    p.disable();
                }
                save(&state)?;
                println!("prefix '{}' {}", args[1], args[0]);
            }
            "list" => {
                for p in manager(&state).list_prefixes() {
                    println!(
                        "{} {} {} {}",
                        p.name,
                        p.path.display(),
                        p.arch.as_str(),
                        if p.enabled { "enabled" } else { "disabled" }
                    );
                }
            }
            "get" => {
                if args.len() != 2 {
                    return Err("usage: sigmaos-wine get <name>".into());
                }
                let m = manager(&state);
                let p = m.get_prefix(&args[1]).map_err(|e| e.to_string())?;
                println!("name: {}", p.name);
                println!("path: {}", p.path.display());
                println!("arch: {}", p.arch.as_str());
                println!("enabled: {}", p.enabled);
            }
            "env" => {
                if args.len() != 2 {
                    return Err("usage: sigmaos-wine env <name>".into());
                }
                let m = manager(&state);
                let p = m.get_prefix(&args[1]).map_err(|e| e.to_string())?;
                if !p.enabled {
                    return Err(format!("prefix '{}' is disabled", args[1]));
                }
                println!("WINEPREFIX={}", p.path.display());
                println!("WINEARCH={}", p.arch.as_str());
            }
            other => return Err(format!("unknown command: {other}")),
        }
        Ok(())
    })();
    match result {
        Ok(()) => {}
        Err(e) => {
            eprintln!("sigmaos-wine: {e}");
            if e.starts_with("unknown command") {
                usage();
            }
            exit(1);
        }
    }
}
