//! `keybund export` and `keybund import FILE`: another computer.

use std::path::Path;
use std::process::ExitCode;

use anyhow::{bail, Result};
use console::style;
use dialoguer::MultiSelect;
use keybund_core::apply::{self};
use keybund_core::{
    store,
    transfer::{self, TransferState},
    Env,
};

use super::{confirm_and_apply, host_label, interactive, theme};
use crate::ui;

pub fn export(env: &Env, file: Option<&Path>, force: bool) -> Result<ExitCode> {
    let Some(file) = file else {
        print!("{}", transfer::export(env)?);
        return Ok(ExitCode::SUCCESS);
    };
    if file.exists() && !force {
        bail!("{} gibt es schon – mit --force überschreiben", file.display());
    }
    transfer::export_to(env, file)?;
    ui::success(&format!("Exportiert nach {}", file.display()));
    ui::hint("SSH-Keys sind nicht dabei – die kopierst du getrennt aus ~/.ssh.");
    ui::hint(&format!("Auf dem anderen Rechner: keybund import {}", file.display()));
    Ok(ExitCode::SUCCESS)
}

/// Imports an export of another computer. Entries that are here with other
/// values are replaced only when chosen or with `--replace`.
pub fn import_file(env: &Env, file: &Path, all: bool, yes: bool, replace: bool) -> Result<ExitCode> {
    let items = transfer::preview(env, file)?;
    ui::heading(&format!("In {}:", file.display()));
    for i in &items {
        let state = match i.state {
            TransferState::New => style("neu").green(),
            TransferState::Same => style("schon da").dim(),
            TransferState::Different => style("hier anders").yellow(),
        };
        println!("  {} {} {state}", style(&i.profile.name).bold(), style(format!("({})", i.profile.id)).dim());
        ui::row("Key", &i.profile.key.path);
        let hosts: Vec<String> = i.profile.hosts.iter().map(host_label).collect();
        ui::row("Hosts", &hosts.join(", "));
    }
    println!();
    let open: Vec<_> = items.iter().filter(|i| i.state != TransferState::Same).collect();
    if open.is_empty() {
        ui::success("Alles schon da");
        return Ok(ExitCode::SUCCESS);
    }
    let preset = |i: &transfer::TransferItem| i.state == TransferState::New || replace;
    let ids: Vec<String> = if all || yes || !interactive() {
        if !all && !yes {
            ui::hint("Mit --all oder --yes importieren.");
            return Ok(ExitCode::SUCCESS);
        }
        for i in open.iter().filter(|i| !preset(i)) {
            ui::warn(&format!("{} bleibt, wie es hier ist – mit --replace ersetzen", i.profile.name));
        }
        open.iter().filter(|i| preset(i)).map(|i| i.profile.id.clone()).collect()
    } else {
        let labels: Vec<String> = open
            .iter()
            .map(|i| {
                let note = if i.state == TransferState::Different { " – ersetzt den Eintrag hier" } else { "" };
                format!("{}{note}", i.profile.name)
            })
            .collect();
        let picked = MultiSelect::with_theme(&theme())
            .with_prompt("Welche importieren? (Leertaste wählt, Enter bestätigt)")
            .items(&labels)
            .defaults(&open.iter().map(|i| preset(i)).collect::<Vec<_>>())
            .interact()?;
        picked.into_iter().map(|n| open[n].profile.id.clone()).collect()
    };
    if ids.is_empty() {
        return Ok(ExitCode::SUCCESS);
    }
    let done = transfer::import(env, file, &ids)?;
    ui::success(&format!("{} Eintrag/Einträge importiert: {}", done.ids.len(), done.ids.join(", ")));
    if !confirm_and_apply(env, &apply::plan(env, &store::load(env)?)?, yes)? {
        ui::warn("Configs nicht geschrieben – später mit `keybund apply`.");
    }
    if !done.missing_keys.is_empty() {
        ui::warn("Diese Key-Dateien fehlen noch – samt .pub vom anderen Rechner kopieren:");
        for path in &done.missing_keys {
            ui::hint(path);
        }
    }
    Ok(ExitCode::SUCCESS)
}
