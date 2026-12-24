//! Confirming a host key before ssh connects.

use anyhow::{bail, Result};
use console::style;
use dialoguer::Confirm;
use keybund_core::model::{HostEntry, Profile, Settings};
use keybund_core::Env;

use super::{interactive, theme};
use crate::ui;

/// Makes sure the host key is known before ssh connects: pinned keys are
/// added, unknown ones are shown and confirmed (or `keybund trust` is
/// suggested without a terminal).
pub(super) fn host_key_ok(
    env: &Env,
    settings: &Settings,
    profile: &Profile,
    host: &HostEntry,
    yes: bool,
) -> Result<()> {
    let check = keybund_core::hostkeys::check(env, settings, profile, host)?;
    confirm_host_key(env, settings, profile, host, yes, check)
}

/// Acts on a host key check already made – each check scans the server,
/// and sshd 9.8+ counts every scan against the address (see `hostkeys::scan`).
pub(super) fn confirm_host_key(
    env: &Env,
    settings: &Settings,
    profile: &Profile,
    host: &HostEntry,
    yes: bool,
    check: keybund_core::hostkeys::HostKeyCheck,
) -> Result<()> {
    use keybund_core::hostkeys::{self, HostKeyCheck};
    match check {
        HostKeyCheck::Known => Ok(()),
        // ssh reports the network problem itself.
        HostKeyCheck::Unreachable { .. } => Ok(()),
        HostKeyCheck::Pinned => {
            ui::hint(&format!("Added the published host key of {} to ~/.ssh/known_hosts", host.hostname));
            Ok(())
        }
        HostKeyCheck::Unknown { host: name, file, keys } => {
            println!("First connection to {name}. The server's host key:");
            for k in &keys {
                println!("  {} {}", k.key_type, style(&k.fingerprint).bold());
            }
            ui::hint("Compare it on the server (ssh-keygen -lf /etc/ssh/ssh_host_ed25519_key.pub) or with your hosting provider.");
            let confirmed = yes
                || (interactive()
                    && Confirm::with_theme(&theme())
                        .with_prompt("Does the fingerprint match?")
                        .default(false)
                        .interact()?);
            if !confirmed {
                bail!(
                    "The host key of {name} is not confirmed. Check and confirm it with: keybund trust {} --host {}",
                    profile.id,
                    host.target_name()
                );
            }
            let fingerprints: Vec<String> = keys.iter().map(|k| k.fingerprint.clone()).collect();
            hostkeys::trust(env, settings, profile, host, &fingerprints)?;
            ui::success(&format!("Host key of {name} saved in {file}"));
            Ok(())
        }
    }
}
