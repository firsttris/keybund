//! `keybund` – the right SSH key, automatically, from the terminal.

mod commands;
mod skill;
mod system;
mod ui;

use std::path::PathBuf;
use std::process::ExitCode;

use clap::{Parser, Subcommand};

#[derive(Parser)]
#[command(
    name = "keybund",
    version,
    about = "Der richtige SSH-Key, automatisch – erzeugt Standard-Configs für OpenSSH und Git"
)]
struct Cli {
    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand)]
enum Command {
    /// Keys mit Fingerprint, Git-Ordnern und Hosts auflisten
    List {
        /// Auch archivierte Keys zeigen
        #[arg(long)]
        all: bool,
    },
    /// Einen Key im Detail zeigen
    Show {
        #[arg(value_name = "KEY")]
        profile: String,
    },
    /// Neuen Key anlegen (interaktiv, oder komplett über Optionen)
    New(Box<commands::NewArgs>),
    /// Key ändern: Name, Farbe, Git-Ordner, Hosts, Git-Identität, Key-Datei
    Edit(Box<commands::EditArgs>),
    /// Pubkey eines Keys in die Zwischenablage kopieren
    Copy {
        #[arg(value_name = "KEY")]
        profile: String,
        /// Pubkey nur ausgeben statt kopieren
        #[arg(long)]
        print: bool,
    },
    /// Pubkey eintragen: auf Servern wie ssh-copy-id; bei GitHub, GitLab und
    /// Bitbucket kopiert es den Pubkey und öffnet die Seite zum Einfügen.
    InstallKey {
        #[arg(value_name = "KEY")]
        profile: String,
        /// Nur dieser Host (Alias oder Hostname/IP); ohne: alle Hosts des Keys
        #[arg(long)]
        host: Option<String>,
    },
    /// Host-Keys der Server eines Keys prüfen und bestätigen
    Trust {
        #[arg(value_name = "KEY")]
        profile: String,
        /// Nur dieser Host (Alias oder Hostname/IP)
        #[arg(long)]
        host: Option<String>,
        /// Ohne Rückfrage übernehmen (nur wenn der Fingerprint anders geprüft wurde)
        #[arg(long, short)]
        yes: bool,
    },
    /// Verbindung testen (Exit-Code 0 bei Erfolg)
    Test {
        #[arg(value_name = "KEY")]
        profile: String,
        /// Nur diesen Host (Alias oder Hostname/IP); ohne: alle Hosts des Keys
        #[arg(long)]
        host: Option<String>,
    },
    /// Welcher Key wird hier benutzt? Ohne Argument: aktuelles Verzeichnis
    Which { target: Option<String> },
    /// Repo in den Git-Ordner des passenden Keys klonen
    Clone {
        url: String,
        /// Key, der benutzt werden soll (Standard: der Key für den Host)
        #[arg(long, short, visible_alias = "key", value_name = "KEY")]
        profile: Option<String>,
        /// Zielordner (Standard: <Git-Ordner>/<Reponame>)
        #[arg(long)]
        dest: Option<PathBuf>,
    },
    /// Config-Änderungen als Diff zeigen und schreiben
    Apply {
        /// Nur den Diff zeigen
        #[arg(long)]
        dry_run: bool,
        /// Ohne Rückfrage schreiben
        #[arg(long, short)]
        yes: bool,
    },
    /// Alle Checks ausführen (Exit-Code ≠ 0 bei Problemen)
    Doctor {
        /// Automatische Korrekturen anwenden
        #[arg(long)]
        fix: bool,
    },
    /// Vorhandene Keys in ~/.ssh auflisten
    Keys,
    /// Alle Einträge und Einstellungen in eine Datei für einen anderen Rechner schreiben (ohne SSH-Keys)
    Export {
        /// Zieldatei; ohne: Ausgabe ins Terminal
        #[arg(value_name = "DATEI")]
        file: Option<PathBuf>,
        /// Vorhandene Datei überschreiben
        #[arg(long, requires = "file")]
        force: bool,
    },
    /// Bestehende ~/.ssh/config übernehmen – oder mit DATEI einen Export von einem anderen Rechner
    Import {
        /// Datei aus `keybund export`
        #[arg(value_name = "DATEI", conflicts_with = "keep_old")]
        file: Option<PathBuf>,
        /// Mit DATEI: Einträge ersetzen, die es hier mit anderen Werten schon gibt
        #[arg(long, requires = "file")]
        replace: bool,
        /// Alle Vorschläge ohne Auswahl übernehmen
        #[arg(long)]
        all: bool,
        /// Ohne Rückfragen schreiben, inkl. Entfernen der alten Einträge
        #[arg(long, short)]
        yes: bool,
        /// Übernommene Einträge in ~/.ssh/config stehen lassen
        #[arg(long)]
        keep_old: bool,
    },
    /// Alles entfernen, was Keybund geschrieben hat (Keys bleiben)
    Uninstall {
        /// ~/.ssh/config und ~/.gitconfig aus den Backups von vor Keybund wiederherstellen
        #[arg(long)]
        restore_backups: bool,
        /// Auch profiles.toml löschen
        #[arg(long)]
        purge: bool,
        #[arg(long, short)]
        yes: bool,
    },
    /// Standard-Key setzen (für Repos außerhalb aller Git-Ordner)
    Default {
        #[arg(value_name = "KEY", required_unless_present = "unset")]
        profile: Option<String>,
        /// Keinen Standard-Key mehr (ssh wählt außerhalb der Git-Ordner selbst)
        #[arg(long, conflicts_with = "profile")]
        unset: bool,
    },
    /// Einstellungen zeigen oder ändern, z. B. `keybund config projects-dir ~/work`
    Config { key: Option<String>, value: Option<String> },
    /// Anleitung für KI-Agenten (Skill) ausgeben oder installieren
    Skill {
        #[command(subcommand)]
        action: Option<SkillAction>,
    },
    /// Key archivieren: nach ~/.ssh/archive verschieben, Configs entfernen
    Archive {
        #[arg(value_name = "KEY")]
        profile: String,
        #[arg(long, short)]
        yes: bool,
    },
}

#[derive(Subcommand)]
enum SkillAction {
    /// Skill für Claude Code installieren oder nach einem Update erneuern
    Install {
        /// Skill-Ordner eines anderen Agenten (Standard: ~/.claude/skills)
        #[arg(long, value_name = "ORDNER")]
        dir: Option<PathBuf>,
    },
}

fn main() -> ExitCode {
    let cli = Cli::parse();
    match run(cli) {
        Ok(code) => code,
        Err(e) => {
            ui::error(&format!("{e:#}"));
            ExitCode::from(2)
        }
    }
}

fn run(cli: Cli) -> anyhow::Result<ExitCode> {
    let env = keybund_core::Env::from_system()?;
    // Commands that change profiles.toml or the configs wait for the app
    // or another keybund run to finish.
    let writes = matches!(
        cli.command,
        Command::New(_)
            | Command::Edit(_)
            | Command::Apply { .. }
            | Command::Doctor { fix: true }
            | Command::Import { .. }
            | Command::Default { .. }
            | Command::Config { .. }
            | Command::Uninstall { .. }
            | Command::Archive { .. }
            | Command::Trust { .. }
    );
    let _lock = if writes { Some(keybund_core::store::lock(&env)?) } else { None };
    match cli.command {
        Command::List { all } => commands::list(&env, all),
        Command::Show { profile } => commands::show(&env, &profile),
        Command::New(args) => commands::new(&env, *args),
        Command::Edit(args) => commands::edit(&env, *args),
        Command::Copy { profile, print } => commands::copy(&env, &profile, print),
        Command::Test { profile, host } => commands::test(&env, &profile, host.as_deref()),
        Command::Trust { profile, host, yes } => commands::trust(&env, &profile, host.as_deref(), yes),
        Command::InstallKey { profile, host } => commands::install_key(&env, &profile, host.as_deref()),
        Command::Which { target } => commands::which(&env, target.as_deref()),
        Command::Clone { url, profile, dest } => commands::clone(&env, &url, profile.as_deref(), dest),
        Command::Apply { dry_run, yes } => commands::apply(&env, dry_run, yes),
        Command::Doctor { fix } => commands::doctor(&env, fix),
        Command::Keys => commands::keys(&env),
        Command::Export { file, force } => commands::export(&env, file.as_deref(), force),
        Command::Import { file: Some(file), all, yes, replace, .. } => {
            commands::import_file(&env, &file, all, yes, replace)
        }
        Command::Import { all, yes, keep_old, .. } => commands::import(&env, all, yes, keep_old),
        Command::Default { profile, .. } => commands::set_default(&env, profile.as_deref()),
        Command::Config { key, value } => commands::config(&env, key.as_deref(), value.as_deref()),
        Command::Uninstall { restore_backups, purge, yes } => commands::uninstall(&env, restore_backups, purge, yes),
        Command::Skill { action: None } => skill::print(),
        Command::Skill { action: Some(SkillAction::Install { dir }) } => skill::install(&env, dir.as_deref()),
        Command::Archive { profile, yes } => commands::archive(&env, &profile, yes),
    }
}

#[cfg(test)]
mod tests {
    use clap::{CommandFactory, Parser};

    #[test]
    fn cli_definition_is_valid() {
        super::Cli::command().debug_assert();
    }

    /// Every example of the skill has to be a command this version accepts.
    #[test]
    fn skill_examples_are_valid_commands() {
        let examples: Vec<&str> = super::skill::SKILL.lines().filter(|l| l.starts_with("keybund ")).collect();
        assert!(examples.len() > 10, "{examples:?}");
        for line in examples {
            if let Err(e) = super::Cli::try_parse_from(line.split_whitespace()) {
                panic!("{line}\n{e}");
            }
        }
    }
}
