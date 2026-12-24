//! `keybund rotate`: a new key for a profile, added everywhere before the old one goes.

use std::process::ExitCode;

use anyhow::{bail, Result};
use console::style;
use dialoguer::{Confirm, Password};
use keybund_core::model::{Config, Profile};
use keybund_core::{apply, history, keygen, keyinstall, probe, provider, rotate, store, Env};

use super::host_key::host_key_ok;
use super::{confirm_and_apply, interactive, theme};
use crate::ui;

pub fn rotate(env: &Env, id: &str, finish: bool, cancel: bool, yes: bool) -> Result<ExitCode> {
    let mut config = store::load(env)?;
    if cancel {
        rotate::cancel(env, &mut config, id)?;
        ui::success("Cancelled, the new key is deleted; the old one stays in use");
        return Ok(ExitCode::SUCCESS);
    }
    if finish {
        return switch(env, &mut config, id, yes);
    }
    if config.profile(id)?.next_key.is_none() {
        rotate::start(env, &mut config, id, Some(passphrase()?))?;
        ui::success("New key created, the old one stays in use until you switch");
    }
    let next = rotate::next_profile(config.profile(id)?)?;
    ui::hint(&next.key.path);
    let missing = add_everywhere(env, &config, id, &next)?;
    if missing.is_empty() {
        ui::success(&format!("The new key works everywhere. Switch over: keybund rotate {id} --finish"));
        if interactive() && Confirm::with_theme(&theme()).with_prompt("Switch over now?").default(true).interact()? {
            return switch(env, &mut config, id, true);
        }
        return Ok(ExitCode::SUCCESS);
    }
    println!("\nNew public key:\n{}", keygen::read_public(env, &next.key)?.line());
    ui::hint(&format!("Add it there, then run `keybund rotate {id}` again. Give up: `keybund rotate {id} --cancel`"));
    Ok(ExitCode::FAILURE)
}

fn passphrase() -> Result<String> {
    if !interactive() {
        return Ok(std::env::var("KEYBUND_PASSPHRASE").unwrap_or_default());
    }
    Ok(Password::with_theme(&theme())
        .with_prompt("Passphrase of the new key (empty for none)")
        .with_confirmation("Repeat", "The passphrases do not match")
        .allow_empty_password(true)
        .interact()?)
}

/// Tests the new key on every host and puts it on the servers that do not know it. Returns the hosts
/// where it does not work yet.
fn add_everywhere(env: &Env, config: &Config, id: &str, next: &Profile) -> Result<Vec<String>> {
    let mut missing = Vec::new();
    for host in &next.hosts {
        let name = host.target_name();
        // Host keys belong to the entry: ssh reads `known_hosts.d/<id>`, whichever key logs in.
        if let Err(e) = host_key_ok(env, &config.settings, config.profile(id)?, host, false) {
            ui::error(&format!("{name}: {e}"));
            missing.push(name.to_string());
            continue;
        }
        let mut result = probe::probe(env, next, host)?;
        if !result.success && result.key_rejected && !host.provider.is_git_host() {
            let installed = keyinstall::install(env, next, host)?;
            if installed.success {
                result = probe::probe(env, next, host)?;
            }
        }
        history::record(env, &next.id, name, &result)?;
        if result.success {
            ui::success(&format!("{name}: {}", result.message));
            continue;
        }
        ui::error(&format!("{name}: {}", result.message));
        if let Some(url) = provider::add_key_url(host.provider, &host.hostname) {
            ui::hint(&format!("Add the new key: {url}"));
        }
        missing.push(name.to_string());
    }
    Ok(missing)
}

fn switch(env: &Env, config: &mut Config, id: &str, yes: bool) -> Result<ExitCode> {
    let profile = config.profile(id)?;
    let Some(state) = rotate::state(env, profile) else { bail!("Start with `keybund rotate {id}`") };
    let works = |name: &str| state.host_tests.iter().any(|t| t.success && t.host.as_deref() == Some(name));
    let open: Vec<&str> = profile.hosts.iter().map(|h| h.target_name()).filter(|n| !works(n)).collect();
    if !open.is_empty() && !yes {
        ui::warn(&format!("The new key was not accepted yet by: {}", open.join(", ")));
        if !interactive() {
            bail!("Without a terminal only with --yes");
        }
        if !Confirm::with_theme(&theme()).with_prompt("Switch over anyway?").default(false).interact()? {
            return Ok(ExitCode::SUCCESS);
        }
    }
    let result = rotate::finish(env, config, id)?;
    ui::success(&format!("Switched to the new key, the old one is at {}", result.key_path));
    confirm_and_apply(env, &apply::plan(env, config)?, true)?;
    for url in &result.remove_key_urls {
        ui::hint(&format!("Remove the old key at the provider: {url}"));
    }
    if config.profile(id)?.hosts.iter().any(|h| !h.provider.is_git_host()) {
        ui::hint(&format!("On servers its line is still in {}", style("~/.ssh/authorized_keys").bold()));
    }
    Ok(ExitCode::SUCCESS)
}
