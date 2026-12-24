//! `keybund import`: taking over `~/.ssh/config`.

use std::process::ExitCode;

use anyhow::Result;
use console::style;
use dialoguer::MultiSelect;
use keybund_core::apply::{self};
use keybund_core::{import as import_mod, store, Env};

use super::{confirm_and_apply, host_label, interactive, print_plan, theme};
use crate::ui;

/// Entries with a key that the import cannot read.
fn print_skipped(skipped: &[import_mod::SkippedBlock]) {
    if skipped.is_empty() {
        return;
    }
    println!();
    ui::heading("Bleibt, wie es ist:");
    for s in skipped {
        println!("  {} {}", s.title, style(format!("(Zeile {})", s.line)).dim());
        ui::hint(&s.reason.to_string());
    }
}

pub fn import(env: &Env, all: bool, yes: bool, keep_old: bool) -> Result<ExitCode> {
    let tty = interactive() && !yes;
    let proposals = import_mod::proposals_for(env)?;
    let skipped = import_mod::skipped_for(env)?;
    if proposals.is_empty() {
        ui::success("Nichts zu übernehmen – ~/.ssh/config enthält keine Einträge mit eigenem Key, die Keybund noch nicht kennt.");
        print_skipped(&skipped);
    } else {
        ui::heading("Aus ~/.ssh/config übernehmbar:");
        for (i, p) in proposals.iter().enumerate() {
            let hosts: Vec<String> = p.profile.hosts.iter().map(host_label).collect();
            println!(
                "  {}. {} {}{}",
                i + 1,
                style(&p.profile.name).bold(),
                style(format!("({})", p.profile.id)).dim(),
                if p.make_default { format!(" {}", style("Default").cyan()) } else { String::new() }
            );
            ui::row("Key", &p.profile.key.path);
            ui::row("Hosts", &hosts.join(", "));
            for note in &p.notes {
                ui::hint(&note.to_string());
            }
        }
        print_skipped(&skipped);
        let chosen: Vec<_> = if all || !tty {
            if !all && !yes {
                println!();
                ui::hint("Mit `keybund import --all` übernehmen.");
                return Ok(ExitCode::SUCCESS);
            }
            // A block whose key file is gone cannot become a key; the others still can.
            for p in proposals.iter().filter(|p| !p.key_exists) {
                ui::warn(&format!("{} übersprungen: Key-Datei {} fehlt", p.profile.name, p.profile.key.path));
            }
            proposals.iter().filter(|p| p.key_exists).cloned().collect()
        } else {
            let labels: Vec<String> =
                proposals.iter().map(|p| format!("{} ({})", p.profile.name, p.profile.key.path)).collect();
            let picked = MultiSelect::with_theme(&theme())
                .with_prompt("Welche übernehmen? (Leertaste wählt, Enter bestätigt)")
                .items(&labels)
                .defaults(&vec![true; labels.len()])
                .interact()?;
            picked.into_iter().map(|i| proposals[i].clone()).collect()
        };
        if chosen.is_empty() {
            return Ok(ExitCode::SUCCESS);
        }
        let ids = import_mod::import(env, &chosen)?;
        ui::success(&format!("{} Key(s) übernommen: {}", ids.len(), ids.join(", ")));
        let config = store::load(env)?;
        if !confirm_and_apply(env, &apply::plan(env, &config)?, yes)? {
            ui::warn("Configs nicht geschrieben – später mit `keybund apply`.");
            return Ok(ExitCode::SUCCESS);
        }
    }

    if keep_old {
        return Ok(ExitCode::SUCCESS);
    }
    let cleanup = import_mod::plan_cleanup(env)?;
    if cleanup.is_empty() {
        return Ok(ExitCode::SUCCESS);
    }
    println!();
    ui::heading("Übernommene Einträge aus ~/.ssh/config entfernen");
    ui::hint("Solange sie dort stehen, bietet ssh ihre Keys zusätzlich an – die Anmeldung kann mit dem falschen Key gelingen.");
    println!();
    // Removing blocks from the user's own file needs a yes: asked, or --yes.
    if !yes && !interactive() {
        print_plan(&cleanup);
        ui::warn("Ohne Terminal nur mit --yes – alte Einträge bleiben vorerst.");
        return Ok(ExitCode::SUCCESS);
    }
    if !confirm_and_apply(env, &cleanup, yes)? {
        ui::warn("Alte Einträge bleiben – `keybund doctor --fix` entfernt sie später.");
    }
    Ok(ExitCode::SUCCESS)
}
