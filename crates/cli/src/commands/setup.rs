//! The state on this computer: `config`, `apply`, `doctor`, `default`, `archive`, `restore`, `delete`, `uninstall`.

use std::process::ExitCode;

use anyhow::{bail, Result};
use dialoguer::Confirm;
use keybund_core::apply::{self};
use keybund_core::doctor::{self, Status};
use keybund_core::model::Config;
use keybund_core::{archive as archive_mod, store, uninstall as uninstall_mod, Env};

use super::{confirm_and_apply, interactive, print_plan, theme};
use crate::ui;

/// Shows or changes a setting (`[settings]` in profiles.toml).
pub fn config(env: &Env, key: Option<&str>, value: Option<&str>) -> Result<ExitCode> {
    let mut config = store::load(env)?;
    let Some(key) = key else {
        let s = &config.settings;
        ui::row("projects-dir", &s.projects_dir);
        ui::row("keys-dir", &s.keys_dir);
        ui::row("absolute-ssh-include", &s.absolute_ssh_include.to_string());
        ui::row("known-hosts-per-profile", &s.known_hosts_per_profile.to_string());
        return Ok(ExitCode::SUCCESS);
    };
    const KEYS: [&str; 4] = ["projects-dir", "keys-dir", "absolute-ssh-include", "known-hosts-per-profile"];
    if !KEYS.contains(&key) {
        bail!("Unknown setting “{key}” ({})", KEYS.join(", "));
    }
    let Some(value) = value else {
        bail!("Value missing: keybund config {key} <value>");
    };
    let flag = |v: &str| match v {
        "true" | "ja" | "an" | "on" | "1" => Ok(true),
        "false" | "nein" | "aus" | "off" | "0" => Ok(false),
        _ => bail!("“{v}” is not a yes/no value (true/false)"),
    };
    let s = &mut config.settings;
    match key {
        "projects-dir" => s.projects_dir = store::normalize_dir(env, value)?,
        "keys-dir" => s.keys_dir = store::normalize_dir(env, value)?,
        "absolute-ssh-include" => s.absolute_ssh_include = flag(value)?,
        "known-hosts-per-profile" => s.known_hosts_per_profile = flag(value)?,
        _ => {
            bail!("Unknown setting “{key}” (projects-dir, keys-dir, absolute-ssh-include, known-hosts-per-profile)")
        }
    }
    store::save(env, &config)?;
    ui::success(&format!("{key} saved"));
    if matches!(key, "absolute-ssh-include" | "known-hosts-per-profile") {
        ui::hint("Run `keybund apply` to use it.");
    }
    Ok(ExitCode::SUCCESS)
}

pub fn apply(env: &Env, dry_run: bool, yes: bool) -> Result<ExitCode> {
    let config = store::load(env)?;
    let plan = apply::plan(env, &config)?;
    if dry_run {
        if plan.is_empty() {
            ui::success("Configs are up to date");
        } else {
            print_plan(&plan);
            println!("{} file(s), +{} −{} lines", plan.changes.len(), plan.added(), plan.removed());
        }
        return Ok(ExitCode::SUCCESS);
    }
    // Writing the user's own files needs a yes: asked, or --yes.
    if !yes && !interactive() && !plan.is_empty() {
        print_plan(&plan);
        bail!("Without a terminal only with --yes");
    }
    confirm_and_apply(env, &plan, yes)?;
    Ok(ExitCode::SUCCESS)
}

pub fn doctor(env: &Env, fix: bool) -> Result<ExitCode> {
    let mut report = doctor::run(env);
    if fix {
        let mut fixes: Vec<doctor::Fix> = report.checks.iter().filter_map(|c| c.fix.clone()).collect();
        fixes.dedup();
        for f in &fixes {
            doctor::fix(env, f)?;
        }
        if !fixes.is_empty() {
            report = doctor::run(env);
        }
    }
    for c in &report.checks {
        ui::status(c.status, &c.title.to_string());
        if c.status != Status::Ok {
            if let Some(d) = &c.detail {
                ui::hint(&d.to_string());
            }
            if c.fix.is_some() && !fix {
                ui::hint("→ `keybund doctor --fix` can fix this");
            }
        }
    }
    let problems = report.problems();
    println!();
    if problems == 0 {
        ui::success("Everything is fine");
        Ok(ExitCode::SUCCESS)
    } else {
        ui::warn(&format!("{problems} problem(s)"));
        Ok(ExitCode::FAILURE)
    }
}

pub fn set_default(env: &Env, id: Option<&str>) -> Result<ExitCode> {
    let mut config = store::load(env)?;
    if let Some(id) = id {
        if config.profile(id)?.archived {
            bail!("Key “{id}” is archived");
        }
    }
    config.default_profile = id.map(str::to_string);
    store::save(env, &config)?;
    match id {
        Some(id) => ui::success(&format!("Default key: {id}")),
        None => ui::success("No default key any more – outside the Git folders ssh chooses the key itself"),
    }
    // Like the app: the choice applies right away.
    let plan = apply::plan(env, &config)?;
    confirm_and_apply(env, &plan, true)?;
    Ok(ExitCode::SUCCESS)
}

pub fn archive(env: &Env, id: &str, yes: bool) -> Result<ExitCode> {
    let mut config: Config = store::load(env)?;
    let name = config.profile(id)?.name.clone();
    if !yes && !interactive() {
        bail!("Without a terminal only with --yes – archiving moves the key");
    }
    if !yes
        && interactive()
        && !Confirm::with_theme(&theme())
            .with_prompt(format!("Archive the key “{name}”? It moves to ~/.ssh/archive/"))
            .default(false)
            .interact()?
    {
        return Ok(ExitCode::SUCCESS);
    }
    let result = archive_mod::archive(env, &mut config, id)?;
    ui::success(&format!("“{name}” archived, the key is at {}", result.key_path));
    let plan = apply::plan(env, &config)?;
    confirm_and_apply(env, &plan, true)?;
    for url in &result.remove_key_urls {
        ui::hint(&format!("Remove the key at the provider: {url}"));
    }
    Ok(ExitCode::SUCCESS)
}

pub fn restore(env: &Env, id: &str) -> Result<ExitCode> {
    let mut config = store::load(env)?;
    let path = archive_mod::restore(env, &mut config, id)?;
    ui::success(&format!("“{}” is active again, the key is at {path}", config.profile(id)?.name));
    let plan = apply::plan(env, &config)?;
    confirm_and_apply(env, &plan, true)?;
    Ok(ExitCode::SUCCESS)
}

pub fn delete(env: &Env, id: &str, yes: bool) -> Result<ExitCode> {
    let mut config = store::load(env)?;
    let name = config.profile(id)?.name.clone();
    if !yes && !interactive() {
        bail!("Without a terminal only with --yes – a deleted key cannot be recovered");
    }
    if !yes
        && !Confirm::with_theme(&theme())
            .with_prompt(format!("Delete the key “{name}” for good? It cannot be recovered"))
            .default(false)
            .interact()?
    {
        return Ok(ExitCode::SUCCESS);
    }
    archive_mod::delete(env, &mut config, id)?;
    ui::success(&format!("“{name}” deleted"));
    Ok(ExitCode::SUCCESS)
}

pub fn uninstall(env: &Env, restore_backups: bool, purge: bool, yes: bool) -> Result<ExitCode> {
    let opts = uninstall_mod::UninstallOptions { restore_backups, purge };
    let preview = uninstall_mod::preview(env, opts)?;
    if preview.plan.is_empty() {
        ui::success("Nothing to remove – Keybund left no traces.");
        return Ok(ExitCode::SUCCESS);
    }
    print_plan(&preview.plan);
    if preview.backups_available && !restore_backups {
        ui::hint("--restore-backups brings ~/.ssh/config and ~/.gitconfig back as they were before Keybund.");
    }
    if !yes
        && interactive()
        && !Confirm::with_theme(&theme()).with_prompt("Remove Keybund?").default(false).interact()?
    {
        return Ok(ExitCode::SUCCESS);
    }
    if !yes && !interactive() {
        bail!("Without a terminal only with --yes");
    }
    let report = uninstall_mod::uninstall(env, &preview.plan)?;
    ui::success(&format!(
        "Keybund removed: {} file(s) changed, {} deleted",
        report.written.len(),
        report.deleted.len()
    ));
    ui::hint("Your keys in ~/.ssh are unchanged.");
    if !purge {
        ui::hint(
            "Your entries are still in ~/.config/keybund/profiles.toml – `keybund apply` sets everything up again.",
        );
    }
    Ok(ExitCode::SUCCESS)
}
