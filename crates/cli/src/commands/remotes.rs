//! `keybund remotes`: repositories that do not use their key, because the remote is `https://`.

use std::process::ExitCode;

use anyhow::Result;
use console::style;
use dialoguer::Confirm;
use keybund_core::model::Profile;
use keybund_core::remotes::{self, HttpsRepo, RepoRemote};
use keybund_core::{store, Env};

use super::{interactive, theme};
use crate::ui;

pub fn remotes(env: &Env, id: Option<&str>, yes: bool) -> Result<ExitCode> {
    let config = store::load(env)?;
    let keys: Vec<&Profile> = match id {
        Some(id) => vec![config.profile(id)?],
        None => config.active_profiles().collect(),
    };
    let found: Vec<(&Profile, Vec<HttpsRepo>)> =
        keys.into_iter().map(|p| (p, remotes::https_repos(env, p))).filter(|(_, r)| !r.is_empty()).collect();
    if found.is_empty() {
        ui::success("No HTTPS remotes in the Git folders");
        return Ok(ExitCode::SUCCESS);
    }
    for (p, repos) in &found {
        ui::heading(&format!("{} ({})", p.name, p.id));
        for r in repos {
            println!("  {} {}", r.path, style(format!("({})", r.remote)).dim());
            ui::hint(&format!("{} → {}", r.url, r.ssh_url));
        }
    }
    println!();
    let count: usize = found.iter().map(|(_, r)| r.len()).sum();
    let confirmed = yes
        || (interactive()
            && Confirm::with_theme(&theme())
                .with_prompt(format!("Switch {count} remote(s) to ssh?"))
                .default(true)
                .interact()?);
    if !confirmed {
        if !interactive() {
            ui::hint("Without a terminal only with --yes.");
        }
        return Ok(ExitCode::SUCCESS);
    }
    for (p, repos) in &found {
        let chosen: Vec<RepoRemote> =
            repos.iter().map(|r| RepoRemote { path: r.path.clone(), remote: r.remote.clone() }).collect();
        remotes::switch_to_ssh(env, p, &chosen)?;
    }
    ui::success(&format!("{count} remote(s) switched to ssh"));
    Ok(ExitCode::SUCCESS)
}
