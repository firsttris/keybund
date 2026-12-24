//! Showing keys: `list`, `show`, `keys`.

use std::process::ExitCode;

use anyhow::Result;
use console::style;
use keybund_core::keygen::{self};
use keybund_core::{history, store, Env};

use super::{format_millis, host_label};
use crate::ui;

pub fn list(env: &Env, all: bool) -> Result<ExitCode> {
    let config = store::load(env)?;
    if config.profiles.is_empty() {
        println!("No keys yet. Create one with `keybund new`.");
        return Ok(ExitCode::SUCCESS);
    }
    for p in config.profiles.iter().filter(|p| all || !p.archived) {
        let info = keygen::key_info(env, &p.key);
        let mut title = format!("{} {}", style(&p.name).bold(), style(format!("({})", p.id)).dim());
        if config.default_profile.as_deref() == Some(p.id.as_str()) {
            title.push_str(&format!(" {}", style("default").cyan()));
        }
        if p.archived {
            title.push_str(&format!(" {}", style("archived").yellow()));
        }
        println!("{title}");
        ui::row("Key", &p.key.path);
        ui::row("Fingerprint", info.fingerprint.as_deref().unwrap_or("– (.pub is missing)"));
        if !p.folders.is_empty() {
            ui::row("Folders", &p.folders.join(", "));
        }
        if !p.hosts.is_empty() {
            let hosts: Vec<String> = p.hosts.iter().map(host_label).collect();
            ui::row("Hosts", &hosts.join(", "));
        }
        println!();
    }
    Ok(ExitCode::SUCCESS)
}

pub fn show(env: &Env, id: &str) -> Result<ExitCode> {
    let config = store::load(env)?;
    let p = config.profile(id)?;
    let info = keygen::key_info(env, &p.key);
    ui::heading(&p.name);
    ui::row("ID", &p.id);
    ui::row("Key", &p.key.path);
    ui::row("Type", info.key_type.as_deref().unwrap_or("–"));
    ui::row("Fingerprint", info.fingerprint.as_deref().unwrap_or("–"));
    ui::row("Created", info.created.as_deref().unwrap_or("–"));
    // Only the git folders use the key's identity; empty fields fall back to ~/.gitconfig.
    if !p.folders.is_empty() {
        let global = keybund_core::gitenv::global_identity(env);
        let own = |v: Option<&str>, fallback: Option<String>| match v.filter(|v| !v.trim().is_empty()) {
            Some(v) => v.to_string(),
            None => match fallback {
                Some(v) => format!("{v} (from ~/.gitconfig)"),
                None => "not set – Git asks at the first commit".into(),
            },
        };
        let g = p.git.as_ref();
        ui::row("Git name", &own(g.map(|g| g.name.as_str()), global.name));
        ui::row("Git e-mail", &own(g.map(|g| g.email.as_str()), global.email));
        ui::row("Signing", if g.is_some_and(|g| g.sign) { "yes" } else { "no" });
    }
    for f in &p.folders {
        ui::row("Folders", f);
    }
    for h in &p.hosts {
        ui::row("Host", &host_label(h));
    }
    let tests = history::load(env);
    for t in history::host_tests(&tests, p) {
        let when = format_millis(t.at);
        let host = t.host.as_deref().unwrap_or_default();
        ui::row("Last test", &format!("{host}: {} ({when})", t.message));
    }
    if history::host_tests(&tests, p).is_empty() {
        if let Some(t) = history::summary(&tests, p) {
            ui::row("Last test", &format!("{} ({})", t.message, format_millis(t.at)));
        }
    }
    if let Some(k) = &info.public_key {
        println!("\n{k}");
    }
    Ok(ExitCode::SUCCESS)
}

pub fn keys(env: &Env) -> Result<ExitCode> {
    let config = store::load(env)?;
    let found = keygen::scan(env, &config)?;
    if found.is_empty() {
        println!("No keys found in ~/.ssh.");
    }
    for c in found {
        let used = c.used_by.map(|p| format!(" {}", style(format!("[{p}]")).cyan())).unwrap_or_default();
        println!("{}{used}", style(&c.key.path).bold());
        ui::row("Type", c.key.key_type.as_deref().unwrap_or("–"));
        ui::row("Fingerprint", c.key.fingerprint.as_deref().unwrap_or("–"));
        if let Some(comment) = &c.key.comment {
            ui::row("Comment", comment);
        }
    }
    Ok(ExitCode::SUCCESS)
}
