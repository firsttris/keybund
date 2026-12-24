//! `keybund edit`.

use std::process::ExitCode;

use anyhow::{bail, Context, Result};
use clap::Args;
use keybund_core::apply::{self};
use keybund_core::keygen::{self};
use keybund_core::model::{HostEntry, KeyRef, Profile, Provider};
use keybund_core::{store, Env};

use super::list::show;
use super::{confirm_and_apply, host_label, ProviderArg};
use crate::ui;

#[derive(Args)]
#[command(group(clap::ArgGroup::new("host_target").args(["add_host", "edit_host"])))]
pub struct EditArgs {
    /// Key-ID
    #[arg(value_name = "KEY")]
    profile: String,
    /// Neuer Anzeigename
    #[arg(long)]
    name: Option<String>,
    #[arg(long)]
    color: Option<String>,
    /// Git-Ordner hinzufügen (wird angelegt, falls nötig)
    #[arg(long, value_name = "ORDNER")]
    add_folder: Vec<String>,
    /// Git-Ordner entfernen
    #[arg(long, value_name = "ORDNER")]
    remove_folder: Vec<String>,
    #[arg(long)]
    git_name: Option<String>,
    #[arg(long)]
    git_email: Option<String>,
    /// Commits signieren
    #[arg(long, conflicts_with = "no_sign")]
    sign: bool,
    /// Commits nicht signieren
    #[arg(long)]
    no_sign: bool,
    /// Host hinzufügen, z. B. gitlab.kunde.de
    #[arg(long, value_name = "HOSTNAME")]
    add_host: Option<String>,
    /// Host ändern (Alias oder Hostname); nicht Angegebenes bleibt
    #[arg(long, value_name = "HOST")]
    edit_host: Option<String>,
    /// Neuer Hostname oder neue IP (mit --edit-host)
    #[arg(long, requires = "edit_host", conflicts_with = "add_host")]
    hostname: Option<String>,
    /// SSH-Alias des Hosts; mit --edit-host entfernt "" ihn
    #[arg(long, requires = "host_target")]
    alias: Option<String>,
    /// Benutzer; mit --edit-host entfernt "" ihn
    #[arg(long, requires = "host_target")]
    user: Option<String>,
    #[arg(long, requires = "host_target")]
    port: Option<u16>,
    #[arg(long, value_enum, requires = "host_target")]
    provider: Option<ProviderArg>,
    /// Host entfernen (Alias oder Hostname)
    #[arg(long, value_name = "HOST")]
    remove_host: Vec<String>,
    /// Anderen, vorhandenen Key verwenden
    #[arg(long)]
    key: Option<String>,
    /// Ohne Rückfrage schreiben
    #[arg(long, short)]
    yes: bool,
    /// Nur profiles.toml ändern, Configs nicht schreiben
    #[arg(long)]
    no_apply: bool,
}

/// The host called `name`: by alias first, then by hostname – which several
/// accounts of one key can share, so it has to be unambiguous.
fn host_to_edit<'a>(p: &'a mut Profile, name: &str) -> Result<&'a mut HostEntry> {
    let index = p.hosts.iter().position(|h| h.target_name().eq_ignore_ascii_case(name));
    let index = match index {
        Some(i) => i,
        None => {
            let same: Vec<usize> =
                (0..p.hosts.len()).filter(|&i| p.hosts[i].hostname.eq_ignore_ascii_case(name)).collect();
            match same[..] {
                [i] => i,
                [] => bail!("Key „{}“ hat keinen Host {name}", p.id),
                _ => bail!("{name} gibt es bei Key „{}“ mehrfach – bitte den Alias angeben", p.id),
            }
        }
    };
    Ok(&mut p.hosts[index])
}

pub fn edit(env: &Env, args: EditArgs) -> Result<ExitCode> {
    let mut config = store::load(env)?;
    let before = config.profile(&args.profile)?.clone();
    let p = config.profile_mut(&args.profile)?;
    let mut changes: Vec<String> = Vec::new();

    if let Some(name) = args.name.as_deref().map(str::trim).filter(|n| !n.is_empty()) {
        changes.push(format!("Name: {name}"));
        p.name = name.to_string();
    }
    if let Some(color) = &args.color {
        changes.push(format!("Farbe: {color}"));
        p.color = Some(color.clone());
    }
    for folder in &args.add_folder {
        let normalized = store::normalize_folder(env, folder);
        if !p.folders.contains(&normalized) {
            changes.push(format!("+ Ordner {normalized}"));
            p.folders.push(normalized);
        }
    }
    for folder in &args.remove_folder {
        let normalized = store::normalize_folder(env, folder);
        let count = p.folders.len();
        p.folders.retain(|f| f != &normalized && f != folder);
        if p.folders.len() == count {
            bail!("Key „{}“ hat den Ordner {folder} nicht", p.id);
        }
        changes.push(format!("− Ordner {normalized}"));
    }
    if args.git_name.is_some() || args.git_email.is_some() || args.sign || args.no_sign {
        let mut git = p.git.clone().unwrap_or_default();
        if let Some(n) = &args.git_name {
            git.name = n.clone();
        }
        if let Some(e) = &args.git_email {
            git.email = e.clone();
        }
        if args.sign {
            git.sign = true;
        }
        if args.no_sign {
            git.sign = false;
        }
        // Empty name or e-mail: git keeps the one from ~/.gitconfig. Signing
        // needs the key's own e-mail (validated when saving).
        let shown = |v: &str, label: &str| {
            if v.trim().is_empty() {
                format!("{label} aus ~/.gitconfig")
            } else {
                v.to_string()
            }
        };
        changes.push(format!(
            "Git: {} <{}>{}",
            shown(&git.name, "Name"),
            shown(&git.email, "E-Mail"),
            if git.sign { ", signiert" } else { "" }
        ));
        let empty = git.name.trim().is_empty() && git.email.trim().is_empty() && !git.sign;
        p.git = if empty { None } else { Some(git) };
    }
    if let Some(hostname) = &args.add_host {
        let provider: Provider = args.provider.map(Into::into).unwrap_or_else(|| Provider::detect(hostname));
        let host = HostEntry {
            alias: args.alias.as_deref().map(|a| a.trim().to_lowercase()).filter(|a| !a.is_empty()),
            hostname: hostname.trim().to_lowercase(),
            user: args.user.as_deref().map(|u| u.trim().to_string()).filter(|u| !u.is_empty()),
            port: args.port,
            provider,
        };
        changes.push(format!("+ Host {}", host_label(&host)));
        p.hosts.push(host);
    }
    if let Some(name) = &args.edit_host {
        let host = host_to_edit(p, name)?;
        let old = host_label(host);
        if let Some(hostname) = &args.hostname {
            host.hostname = hostname.trim().to_lowercase();
        }
        if let Some(alias) = &args.alias {
            host.alias = Some(alias.trim().to_lowercase()).filter(|a| !a.is_empty());
        }
        if let Some(user) = &args.user {
            host.user = Some(user.trim().to_string()).filter(|u| !u.is_empty());
        }
        host.port = args.port.or(host.port);
        host.provider = args.provider.map(Into::into).unwrap_or(host.provider);
        changes.push(format!("Host {old} → {}", host_label(host)));
    }
    for name in &args.remove_host {
        let count = p.hosts.len();
        // By alias or hostname, like test and trust.
        p.hosts.retain(|h| {
            !(h.alias.as_deref().is_some_and(|a| a.eq_ignore_ascii_case(name)) || h.hostname.eq_ignore_ascii_case(name))
        });
        if p.hosts.len() == count {
            bail!("Key „{}“ hat keinen Host {name}", p.id);
        }
        changes.push(format!("− Host {name}"));
    }
    if let Some(key) = &args.key {
        let path = env.contract(&env.expand(key));
        keygen::read_public(env, &KeyRef { path: path.clone(), comment: None })?;
        changes.push(format!("Key: {path}"));
        p.key = KeyRef { path, comment: None };
    }

    if changes.is_empty() {
        // Only the profile is shown here; its exit code is the edit's, success
        let _ = show(env, &args.profile)?;
        println!();
        ui::hint("Nichts geändert – Optionen siehe `keybund edit --help`.");
        return Ok(ExitCode::SUCCESS);
    }
    if *p == before {
        ui::success("Keine Änderung");
        return Ok(ExitCode::SUCCESS);
    }
    // Validated first, so a rejected folder leaves nothing behind; created
    // before saving, so a folder that cannot be created saves nothing either.
    store::validate_in(env, &config)?;
    for folder in &args.add_folder {
        let path = env.expand(folder.trim());
        std::fs::create_dir_all(&path).with_context(|| format!("Ordner {folder} kann nicht angelegt werden"))?;
    }
    store::save(env, &config)?;
    keybund_core::history::forget_changed_hosts(env, &before, config.profile(&args.profile)?)?;
    for c in &changes {
        ui::row("", c);
    }
    ui::success(&format!("Key „{}“ gespeichert", args.profile));
    if args.no_apply {
        return Ok(ExitCode::SUCCESS);
    }
    let plan = apply::plan(env, &config)?;
    if !confirm_and_apply(env, &plan, args.yes)? {
        ui::warn("Configs nicht geschrieben – später mit `keybund apply`.");
    }
    Ok(ExitCode::SUCCESS)
}
