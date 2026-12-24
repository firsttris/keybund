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
    ui::heading("Stays as it is:");
    for s in skipped {
        println!("  {} {}", s.title, style(format!("(line {})", s.line)).dim());
        ui::hint(&s.reason.to_string());
    }
}

pub fn import(env: &Env, all: bool, yes: bool, keep_old: bool) -> Result<ExitCode> {
    let tty = interactive() && !yes;
    let proposals = import_mod::proposals_for(env)?;
    let skipped = import_mod::skipped_for(env)?;
    if proposals.is_empty() {
        ui::success(
            "Nothing to take over – ~/.ssh/config has no entries with their own key that Keybund does not know yet.",
        );
        print_skipped(&skipped);
    } else {
        ui::heading("Can be taken over from ~/.ssh/config:");
        for (i, p) in proposals.iter().enumerate() {
            let hosts: Vec<String> = p.profile.hosts.iter().map(host_label).collect();
            println!(
                "  {}. {} {}{}",
                i + 1,
                style(&p.profile.name).bold(),
                style(format!("({})", p.profile.id)).dim(),
                if p.make_default { format!(" {}", style("default").cyan()) } else { String::new() }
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
                ui::hint("Take them over with `keybund import --all`.");
                return Ok(ExitCode::SUCCESS);
            }
            // A block whose key file is gone cannot become a key; the others still can.
            for p in proposals.iter().filter(|p| !p.key_exists) {
                ui::warn(&format!("{} skipped: the key file {} is missing", p.profile.name, p.profile.key.path));
            }
            proposals.iter().filter(|p| p.key_exists).cloned().collect()
        } else {
            let labels: Vec<String> =
                proposals.iter().map(|p| format!("{} ({})", p.profile.name, p.profile.key.path)).collect();
            let picked = MultiSelect::with_theme(&theme())
                .with_prompt("Which ones to take over? (space selects, enter confirms)")
                .items(&labels)
                .defaults(&vec![true; labels.len()])
                .interact()?;
            picked.into_iter().map(|i| proposals[i].clone()).collect()
        };
        if chosen.is_empty() {
            return Ok(ExitCode::SUCCESS);
        }
        let ids = import_mod::import(env, &chosen)?;
        ui::success(&format!("{} key(s) taken over: {}", ids.len(), ids.join(", ")));
        let config = store::load(env)?;
        if !confirm_and_apply(env, &apply::plan(env, &config)?, yes)? {
            ui::warn("Configs not written – do it later with `keybund apply`.");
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
    ui::heading("Remove the entries that were taken over from ~/.ssh/config");
    ui::hint("As long as they are there, ssh offers their keys as well – a login can succeed with the wrong key.");
    println!();
    // Removing blocks from the user's own file needs a yes: asked, or --yes.
    if !yes && !interactive() {
        print_plan(&cleanup);
        ui::warn("Without a terminal only with --yes – the old entries stay for now.");
        return Ok(ExitCode::SUCCESS);
    }
    if !confirm_and_apply(env, &cleanup, yes)? {
        ui::warn("The old entries stay – `keybund doctor --fix` removes them later.");
    }
    Ok(ExitCode::SUCCESS)
}
