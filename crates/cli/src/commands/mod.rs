//! The commands of the CLI, a file per topic; what they share is here.

mod connect;
mod edit;
mod host_key;
mod import;
mod list;
mod new;
mod passphrase;
mod remotes;
mod repo;
mod rotate;
mod setup;
mod transfer;

pub use connect::*;
pub use edit::*;
pub use import::*;
pub use list::*;
pub use new::*;
pub use passphrase::*;
pub use remotes::*;
pub use repo::*;
pub use rotate::*;
pub use setup::*;
pub use transfer::*;

use std::io::IsTerminal;

use anyhow::{Context, Result};
use clap::ValueEnum;
use dialoguer::{theme::ColorfulTheme, Confirm, Input};
use keybund_core::apply::{ChangeKind, Plan};
use keybund_core::model::{HostEntry, Provider};
use keybund_core::{keygen, Env};

use crate::ui;

fn interactive() -> bool {
    std::io::stdin().is_terminal() && std::io::stdout().is_terminal()
}

fn theme() -> ColorfulTheme {
    ColorfulTheme::default()
}

fn ask(prompt: &str, default: Option<String>) -> Result<String> {
    let theme = theme();
    let mut input = Input::<String>::with_theme(&theme).with_prompt(prompt);
    if let Some(d) = default {
        input = input.default(d);
    }
    Ok(input.interact_text()?)
}

fn require<T>(value: Option<T>, flag: &str) -> Result<T> {
    value.with_context(|| format!("{flag} is missing (without a terminal every answer has to be an option)"))
}

fn host_label(h: &HostEntry) -> String {
    match &h.alias {
        Some(a) => format!("{a} → {}", h.hostname),
        None => format!("{} ({})", h.hostname, h.provider.display_name()),
    }
}

fn print_plan(plan: &Plan) {
    for c in &plan.changes {
        let label = match c.kind {
            ChangeKind::Create => "new",
            ChangeKind::Modify => "changed",
            ChangeKind::Delete => "deleted",
        };
        ui::heading(&format!("{} · {label} (+{} −{})", c.path, c.added, c.removed));
        ui::diff(&c.diff);
        println!();
    }
}

/// Shows the plan and writes it after confirmation. Returns `false` if the
/// user declined.
fn confirm_and_apply(env: &Env, plan: &Plan, yes: bool) -> Result<bool> {
    if plan.is_empty() {
        ui::success("Configs are up to date");
        return Ok(true);
    }
    print_plan(plan);
    // A script or a pipe cannot answer: the files are only written with --yes.
    if !yes && !interactive() {
        ui::warn("Without a terminal only with --yes – configs not written.");
        return Ok(false);
    }
    if !yes
        && !Confirm::with_theme(&theme())
            .with_prompt(format!("Write {} file(s)?", plan.changes.len()))
            .default(true)
            .interact()?
    {
        return Ok(false);
    }
    let report = keybund_core::apply::apply(env, plan)?;
    for b in &report.backups {
        ui::hint(&format!("Backup: {b}"));
    }
    ui::success(&format!(
        "{} file(s) written{}",
        report.written.len(),
        if report.deleted.is_empty() { String::new() } else { format!(", {} deleted", report.deleted.len()) }
    ));
    Ok(true)
}

/// `YYYY-MM-DD HH:MM` (UTC) of a timestamp in milliseconds.
fn format_millis(ms: f64) -> String {
    let secs = (ms / 1000.0) as u64;
    let time = secs % 86_400;
    format!("{} {:02}:{:02} UTC", keygen::format_date(secs), time / 3600, time % 3600 / 60)
}

#[derive(Copy, Clone, ValueEnum)]
pub enum ProviderArg {
    Github,
    Gitlab,
    Bitbucket,
    Generic,
}

impl From<ProviderArg> for Provider {
    fn from(p: ProviderArg) -> Self {
        match p {
            ProviderArg::Github => Provider::Github,
            ProviderArg::Gitlab => Provider::Gitlab,
            ProviderArg::Bitbucket => Provider::Bitbucket,
            ProviderArg::Generic => Provider::Generic,
        }
    }
}
