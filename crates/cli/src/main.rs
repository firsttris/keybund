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
    about = "The right SSH key, automatically – writes plain configuration for OpenSSH and Git"
)]
struct Cli {
    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand)]
enum Command {
    /// List the keys with fingerprint, Git folders and hosts
    List {
        /// Show archived keys as well
        #[arg(long)]
        all: bool,
    },
    /// Show one key in detail
    Show {
        #[arg(value_name = "KEY")]
        profile: String,
    },
    /// Create a key (asks in the terminal, or everything through options)
    New(Box<commands::NewArgs>),
    /// Change a key: name, color, Git folders, hosts, Git identity, key file
    Edit(Box<commands::EditArgs>),
    /// Copy a key's public key to the clipboard
    Copy {
        #[arg(value_name = "KEY")]
        profile: String,
        /// Print the public key instead of copying it
        #[arg(long)]
        print: bool,
    },
    /// Add the public key: on servers like ssh-copy-id; for GitHub, GitLab and
    /// Bitbucket it copies the key and opens the page where you paste it.
    InstallKey {
        #[arg(value_name = "KEY")]
        profile: String,
        /// Only this host (alias or hostname/IP); default: all hosts of the key
        #[arg(long)]
        host: Option<String>,
    },
    /// Check and confirm the host keys of a key's servers
    Trust {
        #[arg(value_name = "KEY")]
        profile: String,
        /// Only this host (alias or hostname/IP)
        #[arg(long)]
        host: Option<String>,
        /// Accept without asking (only if you checked the fingerprint some other way)
        #[arg(long, short)]
        yes: bool,
    },
    /// Test the connection (exit code 0 on success)
    Test {
        #[arg(value_name = "KEY", required_unless_present = "all")]
        profile: Option<String>,
        /// Test every host of every key
        #[arg(long, conflicts_with_all = ["profile", "host"])]
        all: bool,
        /// Only this host (alias or hostname/IP); default: all hosts of the key
        #[arg(long)]
        host: Option<String>,
    },
    /// Which key is used here? Without an argument: the current directory
    Which { target: Option<String> },
    /// Clone a repository into the Git folder of the matching key
    Clone {
        url: String,
        /// The key to use (default: the one for the host)
        #[arg(long, short, visible_alias = "key", value_name = "KEY")]
        profile: Option<String>,
        /// Target folder (default: <Git folder>/<repository name>)
        #[arg(long)]
        dest: Option<PathBuf>,
    },
    /// Find repositories with HTTPS remotes in the Git folders and switch them to ssh
    Remotes {
        /// Only the folders of this key; default: all keys
        #[arg(value_name = "KEY")]
        profile: Option<String>,
        /// Switch without asking
        #[arg(long, short)]
        yes: bool,
    },
    /// Show the changes to the configuration as a diff and write them
    Apply {
        /// Only show the diff
        #[arg(long)]
        dry_run: bool,
        /// Write without asking
        #[arg(long, short)]
        yes: bool,
    },
    /// Run all checks (exit code 1 if there are problems)
    Doctor {
        /// Apply the automatic fixes
        #[arg(long)]
        fix: bool,
    },
    /// List the keys in ~/.ssh
    Keys,
    /// Write all entries and settings to a file for another computer (without SSH keys)
    Export {
        /// Target file; default: print to the terminal
        #[arg(value_name = "FILE")]
        file: Option<PathBuf>,
        /// Overwrite an existing file
        #[arg(long, requires = "file")]
        force: bool,
    },
    /// Take over an existing ~/.ssh/config – or, with FILE, an export of another computer
    Import {
        /// A file from `keybund export`
        #[arg(value_name = "FILE", conflicts_with = "keep_old")]
        file: Option<PathBuf>,
        /// With FILE: replace entries that exist here with other values
        #[arg(long, requires = "file")]
        replace: bool,
        /// Take all proposals without choosing
        #[arg(long)]
        all: bool,
        /// Write without asking, including the removal of the old entries
        #[arg(long, short)]
        yes: bool,
        /// Keep the entries that were taken over in ~/.ssh/config
        #[arg(long)]
        keep_old: bool,
    },
    /// Remove everything Keybund wrote (your keys stay)
    Uninstall {
        /// Restore ~/.ssh/config and ~/.gitconfig from the backups made before Keybund
        #[arg(long)]
        restore_backups: bool,
        /// Delete profiles.toml as well
        #[arg(long)]
        purge: bool,
        #[arg(long, short)]
        yes: bool,
    },
    /// Set the default key (for repositories outside all Git folders)
    Default {
        #[arg(value_name = "KEY", required_unless_present = "unset")]
        profile: Option<String>,
        /// No default key any more (outside the Git folders ssh chooses itself)
        #[arg(long, conflicts_with = "profile")]
        unset: bool,
    },
    /// Show or change settings, e.g. `keybund config projects-dir ~/work`
    Config { key: Option<String>, value: Option<String> },
    /// Print or install the instructions for AI agents (skill)
    Skill {
        #[command(subcommand)]
        action: Option<SkillAction>,
    },
    /// Set, change or remove the passphrase of a key
    Passphrase {
        #[arg(value_name = "KEY")]
        profile: String,
    },
    /// Replace a key: create a new one, add it everywhere, test it, then switch and archive the old one
    Rotate {
        #[arg(value_name = "KEY")]
        profile: String,
        /// Switch to the new key and archive the old one
        #[arg(long, conflicts_with = "cancel")]
        finish: bool,
        /// Delete the new key, keep the old one
        #[arg(long)]
        cancel: bool,
        /// Switch even if the new key does not work everywhere yet
        #[arg(long, short)]
        yes: bool,
    },
    /// Bring an archived key back, with everything it was used for
    Restore {
        #[arg(value_name = "KEY")]
        profile: String,
    },
    /// Delete an archived key for good, with its files
    Delete {
        #[arg(value_name = "KEY")]
        profile: String,
        /// Delete without asking
        #[arg(long, short)]
        yes: bool,
    },
    /// Archive a key: move it to ~/.ssh/archive, remove its configuration
    Archive {
        #[arg(value_name = "KEY")]
        profile: String,
        #[arg(long, short)]
        yes: bool,
    },
}

#[derive(Subcommand)]
enum SkillAction {
    /// Install the skill for Claude Code, or renew it after an update
    Install {
        /// Skills folder of another agent (default: ~/.claude/skills)
        #[arg(long, value_name = "DIR")]
        dir: Option<PathBuf>,
    },
}

fn main() -> ExitCode {
    // The command line speaks English only, also in the messages of the core.
    keybund_core::i18n::set_lang(keybund_core::i18n::Lang::En);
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
            | Command::Restore { .. }
            | Command::Delete { .. }
            | Command::Rotate { .. }
            | Command::Passphrase { .. }
            | Command::Trust { .. }
    );
    let _lock = if writes { Some(keybund_core::store::lock(&env)?) } else { None };
    match cli.command {
        Command::List { all } => commands::list(&env, all),
        Command::Show { profile } => commands::show(&env, &profile),
        Command::New(args) => commands::new(&env, *args),
        Command::Edit(args) => commands::edit(&env, *args),
        Command::Copy { profile, print } => commands::copy(&env, &profile, print),
        Command::Test { profile, host, .. } => commands::test(&env, profile.as_deref(), host.as_deref()),
        Command::Trust { profile, host, yes } => commands::trust(&env, &profile, host.as_deref(), yes),
        Command::InstallKey { profile, host } => commands::install_key(&env, &profile, host.as_deref()),
        Command::Which { target } => commands::which(&env, target.as_deref()),
        Command::Clone { url, profile, dest } => commands::clone(&env, &url, profile.as_deref(), dest),
        Command::Remotes { profile, yes } => commands::remotes(&env, profile.as_deref(), yes),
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
        Command::Passphrase { profile } => commands::passphrase(&env, &profile),
        Command::Rotate { profile, finish, cancel, yes } => commands::rotate(&env, &profile, finish, cancel, yes),
        Command::Restore { profile } => commands::restore(&env, &profile),
        Command::Delete { profile, yes } => commands::delete(&env, &profile, yes),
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
