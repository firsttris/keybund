//! Getting a key onto a host and testing it: `copy`, `install-key`, `trust`, `test`.

use std::process::ExitCode;

use anyhow::{bail, Result};
use console::style;
use keybund_core::keygen::{self};
use keybund_core::model::{HostEntry, Profile};
use keybund_core::{history, keyinstall, probe, provider, store, Env};

use super::host_key::{confirm_host_key, host_key_ok};
use crate::{system, ui};

pub fn copy(env: &Env, id: &str, print: bool) -> Result<ExitCode> {
    let config = store::load(env)?;
    let p = config.profile(id)?;
    let public = keygen::read_public(env, &p.key)?.line();
    if print {
        println!("{public}");
        return Ok(ExitCode::SUCCESS);
    }
    system::copy_to_clipboard(&public)?;
    ui::success(&format!("Public key of “{}” copied", p.name));
    Ok(ExitCode::SUCCESS)
}

/// One key, or without `id` every key that has a host.
pub fn test(env: &Env, id: Option<&str>, host: Option<&str>) -> Result<ExitCode> {
    let config = store::load(env)?;
    if let Some(id) = id {
        return run_probe(env, config.profile(id)?, host);
    }
    let mut result = ExitCode::SUCCESS;
    for profile in config.active_profiles().filter(|p| !p.hosts.is_empty()) {
        ui::heading(&profile.name);
        if run_probe(env, profile, None)? != ExitCode::SUCCESS {
            result = ExitCode::FAILURE;
        }
    }
    Ok(result)
}

pub(super) fn run_probe(env: &Env, profile: &Profile, only: Option<&str>) -> Result<ExitCode> {
    if profile.hosts.is_empty() {
        bail!("Key “{}” has no host", profile.id);
    }
    let hosts: Vec<&HostEntry> = profile
        .hosts
        .iter()
        .filter(|h| {
            only.is_none_or(|name| h.target_name().eq_ignore_ascii_case(name) || h.hostname.eq_ignore_ascii_case(name))
        })
        .collect();
    if let (true, Some(name)) = (hosts.is_empty(), only) {
        bail!("Key “{}” has no host {name}", profile.id);
    }
    let mut ok = true;
    let settings = store::load(env)?.settings;
    for host in hosts {
        // An unconfirmed host key fails this host, the others are still tested.
        if let Err(e) = host_key_ok(env, &settings, profile, host, false) {
            ok = false;
            ui::error(&format!("{}: {e}", host.target_name()));
            continue;
        }
        let r = probe::probe(env, profile, host)?;
        // Per host, like the app: the key's summary is computed from these.
        history::record(env, &profile.id, host.target_name(), &r)?;
        if r.success {
            ui::success(&format!("{}: {}", r.host, r.message));
        } else {
            ok = false;
            ui::error(&format!("{}: {}", r.host, r.message));
            print_steps(&r.steps);
            ui::hint(&format!("Command: {}", r.command));
            if r.key_rejected {
                ui::hint(&format!("Add the key: keybund install-key {} --host {}", profile.id, host.target_name()));
            }
        }
    }
    Ok(if ok { ExitCode::SUCCESS } else { ExitCode::FAILURE })
}

/// The steps of a connection test, as a short story.
fn print_steps(steps: &[probe::ProbeStep]) {
    for step in steps {
        let mark = match step.ok {
            Some(true) => style("✓").green(),
            Some(false) => style("✗").red(),
            None => style("·").dim(),
        };
        println!("    {mark} {}", step.text);
    }
}

/// `keybund trust`: confirms the host keys of a profile's hosts.
pub fn trust(env: &Env, id: &str, host: Option<&str>, yes: bool) -> Result<ExitCode> {
    let config = store::load(env)?;
    let p = config.profile(id)?;
    let targets: Vec<&HostEntry> = p
        .hosts
        .iter()
        .filter(|h| {
            host.is_none_or(|name| h.target_name().eq_ignore_ascii_case(name) || h.hostname.eq_ignore_ascii_case(name))
        })
        .collect();
    if targets.is_empty() {
        bail!("Key “{id}” has no host {}", host.unwrap_or_default());
    }
    for target in targets {
        if keybund_core::hostkeys::is_known(env, &config.settings, p, target) {
            ui::success(&format!("{}: host key is known", target.target_name()));
            continue;
        }
        let check = keybund_core::hostkeys::check(env, &config.settings, p, target)?;
        if let keybund_core::hostkeys::HostKeyCheck::Unreachable { .. } = check {
            bail!("{} cannot be reached – host key not checked", target.target_name());
        }
        confirm_host_key(env, &config.settings, p, target, yes, check)?;
    }
    Ok(ExitCode::SUCCESS)
}

/// `keybund install-key`: puts the key on servers (like `ssh-copy-id`);
/// for GitHub, GitLab and Bitbucket it copies the pubkey and opens the page
/// where it is pasted.
pub fn install_key(env: &Env, id: &str, host: Option<&str>) -> Result<ExitCode> {
    let config = store::load(env)?;
    let p = config.profile(id)?;
    let targets: Vec<&HostEntry> = p
        .hosts
        .iter()
        .filter(|h| {
            host.is_none_or(|name| {
                h.ssh_patterns().iter().any(|s| s.eq_ignore_ascii_case(name)) || h.hostname.eq_ignore_ascii_case(name)
            })
        })
        .collect();
    if targets.is_empty() {
        match host {
            Some(name) => bail!("Key “{id}” has no host {name}"),
            None => bail!("Key “{id}” has no host"),
        }
    }
    let mut ok = true;
    for target in targets {
        let success = if target.provider.is_git_host() {
            add_to_account(env, p, target)?
        } else {
            // keyinstall connects with StrictHostKeyChecking=yes: confirm first.
            host_key_ok(env, &config.settings, p, target, false)?;
            ui::hint(&format!("Logging in to {} (password, or a key that is already there) …", target.target_name()));
            let r = keyinstall::install(env, p, target)?;
            if r.success {
                ui::success(&r.message.to_string());
            } else {
                ui::error(&r.message.to_string());
                for line in r.output.lines().take(5) {
                    ui::hint(line);
                }
            }
            r.success
        };
        ok &= success;
    }
    Ok(if ok { ExitCode::SUCCESS } else { ExitCode::FAILURE })
}

/// GitHub & Co.: the pubkey goes into the clipboard and the page to paste
/// it opens in the browser – the account stays the user's business.
fn add_to_account(env: &Env, p: &Profile, host: &HostEntry) -> Result<bool> {
    let name = host.provider.display_name();
    let public = keygen::read_public(env, &p.key)?.line();
    let Some(url) = provider::add_key_url(host.provider, &host.hostname) else {
        bail!("No page to add a key is known for {}", host.hostname);
    };
    match system::copy_to_clipboard(&public) {
        Ok(()) => ui::success("The public key is in the clipboard"),
        Err(_) => println!("{public}"),
    }
    println!("Paste it at {name} as a new SSH key: {url}");
    if p.git.as_ref().is_some_and(|g| g.sign) {
        ui::hint("For signed commits add it there a second time as a “Signing Key”.");
    }
    system::open_url(&url).ok();
    ui::hint(&format!("Then check: keybund test {} --host {}", p.id, host.target_name()));
    Ok(true)
}
