//! sigmaos-tauri — SigmaOS Tauri runtime/toolchain CLI
#![forbid(unsafe_code)]

use sigmaos_tauri::discover_apps;
use std::env;
use std::path::PathBuf;
use std::process::{exit, Command};

fn find_on_path(name: &str) -> Option<PathBuf> {
    let paths = env::var_os("PATH")?;
    for dir in env::split_paths(&paths) {
        let candidate = dir.join(name);
        if candidate.is_file() {
            return Some(candidate);
        }
    }
    None
}

fn search_dirs() -> Vec<PathBuf> {
    let mut dirs: Vec<PathBuf> = Vec::new();
    if let Some(home) = env::var_os("HOME").map(PathBuf::from) {
        dirs.push(home.join("sigmaos/apps"));
        dirs.push(home.join("apps"));
        dirs.push(home.join("src"));
    }
    if let Ok(extra) = env::var("SIGMAOS_TAURI_APPS") {
        dirs.extend(extra.split(':').map(PathBuf::from));
    }
    dirs
}

fn usage() -> ! {
    eprintln!("usage: sigmaos-tauri <command> [args]");
    eprintln!("commands:");
    eprintln!("  info                        toolchain status");
    eprintln!("  apps [dir...]               discover Tauri apps (default search dirs)");
    eprintln!("  dev <app-dir> [args...]     cargo tauri dev in app dir");
    eprintln!("  build <app-dir> [args...]   cargo tauri build in app dir");
    eprintln!("  tauri [args...]             passthrough to cargo-tauri");
    exit(2);
}

fn run_tauri(app_dir: &PathBuf, sub: &str, extra: &[String]) -> Result<(), String> {
    if !app_dir.join("src-tauri").join("tauri.conf.json").is_file() {
        return Err(format!(
            "{} is not a Tauri app (missing src-tauri/tauri.conf.json)",
            app_dir.display()
        ));
    }
    let status = Command::new("cargo")
        .arg("tauri")
        .arg(sub)
        .args(extra)
        .current_dir(app_dir)
        .status()
        .map_err(|e| format!("cannot run cargo tauri: {e}"))?;
    if !status.success() {
        return Err(format!("cargo tauri {sub} exited with {status}"));
    }
    Ok(())
}

fn main() {
    let args: Vec<String> = env::args().skip(1).collect();
    if args.is_empty() {
        usage();
    }
    let result: Result<(), String> = (|| {
        match args[0].as_str() {
            "info" => {
                for tool in ["cargo-tauri", "cargo", "node", "npm", "rustc"] {
                    println!(
                        "{tool}: {}",
                        if find_on_path(tool).is_some() {
                            "yes"
                        } else {
                            "no"
                        }
                    );
                }
            }
            "apps" => {
                let dirs: Vec<PathBuf> = if args.len() > 1 {
                    args[1..].iter().map(PathBuf::from).collect()
                } else {
                    search_dirs()
                };
                let mut found = 0;
                for dir in dirs {
                    for app in discover_apps(&dir) {
                        println!(
                            "{} [{}]",
                            app.root.display(),
                            app.identifier.as_deref().unwrap_or("?")
                        );
                        found += 1;
                    }
                }
                if found == 0 {
                    println!("(no Tauri apps found)");
                }
            }
            "dev" | "build" => {
                if args.len() < 2 {
                    return Err(format!(
                        "usage: sigmaos-tauri {} <app-dir> [args...]",
                        args[0]
                    ))
                    .into();
                }
                let sub = if args[0] == "dev" { "dev" } else { "build" };
                run_tauri(&PathBuf::from(&args[1]), sub, &args[2..])?;
            }
            "tauri" => {
                let status = Command::new("cargo")
                    .arg("tauri")
                    .args(&args[1..])
                    .status()
                    .map_err(|e| format!("cannot run cargo tauri: {e}"))?;
                if !status.success() {
                    return Err(format!("cargo tauri exited with {status}"));
                }
            }
            other => return Err(format!("unknown command: {other}")),
        }
        Ok(())
    })();
    match result {
        Ok(()) => {}
        Err(e) => {
            eprintln!("sigmaos-tauri: {e}");
            if e.starts_with("unknown command") {
                usage();
            }
            exit(1);
        }
    }
}
