//! `keybund which` and `keybund clone`.

use std::path::PathBuf;
use std::process::ExitCode;

use anyhow::{bail, Result};
use dialoguer::Select;
use keybund_core::model::Profile;
use keybund_core::{clone as clone_mod, store, which as which_mod, Env};

use super::{interactive, theme};
use crate::ui;

pub fn which(env: &Env, target: Option<&str>) -> Result<ExitCode> {
    let config = store::load(env)?;
    let r = which_mod::which(env, &config, target.unwrap_or(""))?;
    ui::heading(&r.query);
    ui::row("Key", r.key_path.as_deref().unwrap_or("– (ssh wählt selbst)"));
    if let Some(fp) = &r.fingerprint {
        ui::row("Fingerprint", fp);
    }
    if let Some(id) = &r.profile_id {
        let name = config.profile(id).map(|p| p.name.clone()).unwrap_or_else(|_| id.clone());
        ui::row("Key", &name);
    }
    if let Some(src) = &r.source {
        let via = r.via.as_ref().map(|v| format!(" · via {v}")).unwrap_or_default();
        ui::row("Quelle", &format!("{src}{via}"));
    }
    if let (Some(n), Some(e)) = (&r.git_name, &r.git_email) {
        ui::row("Git-Identität", &format!("{n} <{e}>"));
    }
    if let Some(h) = &r.hostname {
        let user = r.user.as_deref().map(|u| format!("{u}@")).unwrap_or_default();
        let port = r.port.map(|p| format!(":{p}")).unwrap_or_default();
        ui::row("Ziel", &format!("{user}{h}{port}"));
    }
    if let Some(io) = r.identities_only {
        ui::row("IdentitiesOnly", if io { "ja, nur dieser Key wird angeboten" } else { "nein" });
    }
    if let Some(loaded) = r.agent_loaded {
        ui::row("Agent", if loaded { "geladen" } else { "nicht geladen" });
    }
    for n in &r.notes {
        ui::hint(&n.to_string());
    }
    Ok(ExitCode::SUCCESS)
}

pub fn clone(env: &Env, url: &str, profile: Option<&str>, dest: Option<PathBuf>) -> Result<ExitCode> {
    let config = store::load(env)?;
    let parsed = clone_mod::parse_url(url)?;
    let profile: &Profile = match profile {
        Some(id) => config.profile(id)?,
        None => {
            let matches = clone_mod::matching_profiles(&config, &parsed);
            match matches.as_slice() {
                [only] => only,
                [] => bail!("Kein Key hat den Host {} – mit --key wählen", parsed.host),
                many if interactive() => {
                    let items: Vec<&str> = many.iter().map(|p| p.name.as_str()).collect();
                    let idx = Select::with_theme(&theme()).with_prompt("Key").items(&items).default(0).interact()?;
                    many[idx]
                }
                many => {
                    let ids: Vec<&str> = many.iter().map(|p| p.id.as_str()).collect();
                    bail!("Mehrere Keys nutzen {}: {} – mit --key wählen", parsed.host, ids.join(", "))
                }
            }
        }
    };
    let target = match dest {
        Some(d) => d,
        None => clone_mod::target_dir(env, profile, &parsed)?,
    };
    ui::hint(&format!("Key „{}“ → {}", profile.name, env.contract(&target)));
    let target = clone_mod::clone(env, profile, url, Some(target))?;
    ui::success(&format!("Geklont nach {}", env.contract(&target)));
    Ok(ExitCode::SUCCESS)
}
