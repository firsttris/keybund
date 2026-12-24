//! `keybund new`.

use std::process::ExitCode;

use anyhow::{bail, Context, Result};
use clap::Args;
use dialoguer::{Confirm, Password, Select};
use keybund_core::apply::{self};
use keybund_core::keygen::{self, GenerateOptions};
use keybund_core::model::{GitIdentity, HostEntry, KeyRef, Profile, Provider};
use keybund_core::{provider, store, Env};

use super::connect::run_probe;
use super::{ask, confirm_and_apply, interactive, require, theme, ProviderArg};
use crate::{system, ui};

#[derive(Args)]
pub struct NewArgs {
    /// Display name, e.g. "Client C"
    #[arg(long)]
    name: Option<String>,
    /// Key ID (default: derived from the name)
    #[arg(long)]
    id: Option<String>,
    #[arg(long)]
    color: Option<String>,
    #[arg(long, value_enum)]
    provider: Option<ProviderArg>,
    /// Hostname, e.g. github.com or gitlab.client.com
    #[arg(long)]
    host: Option<String>,
    /// SSH alias for a server, e.g. myserver
    #[arg(long)]
    alias: Option<String>,
    #[arg(long)]
    user: Option<String>,
    #[arg(long)]
    port: Option<u16>,
    /// Reach the server through another one: an alias or user@host:port
    #[arg(long, value_name = "HOST")]
    proxy_jump: Option<String>,
    /// Git folder (created if missing)
    #[arg(long)]
    folder: Vec<String>,
    #[arg(long)]
    git_name: Option<String>,
    #[arg(long)]
    git_email: Option<String>,
    /// Sign commits with the SSH key
    #[arg(long)]
    sign: bool,
    /// Use an existing key instead of generating one
    #[arg(long)]
    key: Option<String>,
    /// Comment of a new key
    #[arg(long)]
    comment: Option<String>,
    /// Make it the default key
    #[arg(long)]
    default: bool,
    /// Apply without asking
    #[arg(long, short)]
    yes: bool,
    /// Do not write the configs
    #[arg(long)]
    no_apply: bool,
    /// Do not open the provider's page in the browser
    #[arg(long)]
    no_browser: bool,
}

pub fn new(env: &Env, args: NewArgs) -> Result<ExitCode> {
    let tty = interactive() && !args.yes;
    let mut config = store::load(env)?;

    // 1. Name
    let name = match args.name.clone() {
        Some(n) => n,
        None if tty => ask("Name of the key", None)?,
        None => require(None, "--name")?,
    };
    let id = args.id.clone().unwrap_or_else(|| store::slugify(&name));
    if !store::is_valid_id(&id) {
        bail!("Invalid key ID “{id}” – pass one with --id");
    }
    if config.profiles.iter().any(|p| p.id == id) {
        bail!("There is already a key “{id}”");
    }

    // 2. Provider and host
    let provider: Provider = match args.provider {
        Some(p) => p.into(),
        None if tty => {
            let items: Vec<&str> = Provider::ALL.iter().map(|p| p.display_name()).collect();
            let idx = Select::with_theme(&theme()).with_prompt("Provider").items(&items).default(0).interact()?;
            Provider::ALL[idx]
        }
        None => args.host.as_deref().map(Provider::detect).unwrap_or(Provider::Github),
    };
    let hostname = match args.host.clone() {
        Some(h) => h,
        None if tty => ask("Hostname", provider.default_hostname().map(str::to_string))?,
        None => require(provider.default_hostname().map(str::to_string), "--host")?,
    };
    let alias = match (&args.alias, provider) {
        (Some(a), _) => Some(a.clone()),
        (None, Provider::Generic) if tty => {
            Some(ask("SSH alias (e.g. myserver)", Some(hostname.split('.').next().unwrap_or("server").into()))?)
        }
        _ => None,
    };
    let user = match (&args.user, provider) {
        (Some(u), _) => Some(u.clone()),
        (None, Provider::Generic) if tty => {
            let u = ask("User", Some(std::env::var("USER").unwrap_or_default()))?;
            (!u.is_empty()).then_some(u)
        }
        _ => None,
    };
    // Lower case like the app: ssh matches Host patterns case-sensitively.
    let host = HostEntry {
        alias: alias.map(|a| a.to_lowercase()),
        hostname: hostname.to_lowercase(),
        user,
        port: args.port,
        proxy_jump: args.proxy_jump.clone(),
        provider,
    };

    // 3. Git folder
    let mut folders = args.folder.clone();
    if folders.is_empty() && tty && provider.is_git_host() {
        folders.push(ask("Git folder", Some(config.settings.project_folder(&id)))?);
    }
    let folders: Vec<String> = folders.iter().map(|f| store::normalize_folder(env, f)).collect();

    // 4. Git identity: suggested from ~/.gitconfig; the same values mean
    // "follow ~/.gitconfig", so nothing is stored for the key.
    let git = if provider.is_git_host() || args.git_email.is_some() || args.git_name.is_some() {
        let global = keybund_core::gitenv::global_identity(env);
        let git_name = match args.git_name.clone() {
            Some(n) => n,
            None if tty => ask("Git name", global.name.clone())?,
            None => global.name.clone().unwrap_or_default(),
        };
        let git_email = match args.git_email.clone() {
            Some(e) => e,
            None if tty => ask("Git e-mail", global.email.clone())?,
            None => global.email.clone().unwrap_or_default(),
        };
        let sign = if args.sign || !tty {
            args.sign
        } else {
            Confirm::with_theme(&theme()).with_prompt("Sign commits with this key?").default(false).interact()?
        };
        let same = |v: &str, g: &Option<String>| v.trim() == g.as_deref().unwrap_or_default();
        if !sign && same(&git_name, &global.name) && same(&git_email, &global.email) {
            None
        } else {
            Some(GitIdentity { name: git_name.trim().to_string(), email: git_email.trim().to_string(), sign })
        }
    } else {
        None
    };

    // Check everything before anything is created: a refused key must not
    // leave a key file or folders behind.
    let planned_key = match &args.key {
        Some(path) => env.contract(&env.expand(path)),
        None => config.settings.key_path(&id),
    };
    let mut candidate = config.clone();
    candidate.profiles.push(Profile {
        id: id.clone(),
        name: name.clone(),
        key: KeyRef { path: planned_key, comment: None },
        git: git.clone(),
        folders: folders.clone(),
        hosts: vec![host.clone()],
        ..Default::default()
    });
    store::validate_in(env, &candidate)?;

    // 5. Key
    let key = match args.key.clone() {
        Some(path) => {
            let path = env.contract(&env.expand(&path));
            keygen::read_public(env, &KeyRef { path: path.clone(), comment: None })?;
            KeyRef { path, comment: None }
        }
        None => {
            let path = config.settings.key_path(&id);
            let comment = args.comment.clone().unwrap_or_else(|| default_comment(&id));
            let passphrase = if tty {
                Password::with_theme(&theme())
                    .with_prompt("Passphrase (empty for none)")
                    .with_confirmation("Repeat", "The passphrases do not match")
                    .allow_empty_password(true)
                    .interact()?
            } else {
                std::env::var("KEYBUND_PASSPHRASE").unwrap_or_default()
            };
            let info = keygen::generate(
                env,
                &GenerateOptions { path: path.clone(), comment: comment.clone(), passphrase: Some(passphrase) },
            )?;
            ui::success(&format!("Key created: {path}"));
            ui::hint(info.fingerprint.as_deref().unwrap_or_default());
            KeyRef { path, comment: Some(comment) }
        }
    };
    // Folders only once the key is there: a refused key leaves nothing behind.
    for f in &folders {
        let path = env.expand(f);
        std::fs::create_dir_all(&path).with_context(|| format!("Cannot create the folder {f}"))?;
    }

    let profile = Profile {
        id: id.clone(),
        name: name.clone(),
        color: args.color.clone(),
        key,
        git,
        folders,
        archived: false,
        next_key: None,
        hosts: vec![host.clone()],
    };
    config.profiles.push(profile.clone());
    // Only on request: a standard key replaces ssh's own key choice outside the git folders.
    if args.default {
        config.default_profile = Some(id.clone());
    }
    store::save(env, &config)?;
    ui::success(&format!("Key “{name}” saved"));

    // 6. Show the diff and apply it
    if !args.no_apply {
        let plan = apply::plan(env, &config)?;
        if !confirm_and_apply(env, &plan, args.yes)? {
            ui::warn("Configs not written – do it later with `keybund apply`.");
            return Ok(ExitCode::SUCCESS);
        }
    }

    // 7. Public key to the clipboard, open the provider's page
    let public = keygen::read_public(env, &profile.key)?.line();
    match system::copy_to_clipboard(&public) {
        Ok(()) => ui::success("The public key is in the clipboard"),
        Err(_) => {
            ui::warn("No clipboard available, the public key:");
            println!("{public}");
        }
    }
    if let Some(url) = provider::add_key_url(host.provider, &host.hostname) {
        ui::hint(&format!("Add the key: {url}"));
        if tty && !args.no_browser {
            let _ = system::open_url(&url);
        }
    } else if provider == Provider::Generic {
        ui::hint(&format!("Add the key to the server: keybund install-key {}", profile.id));
    }

    // 8. The key is added → connection test
    if tty
        && Confirm::with_theme(&theme())
            .with_prompt("Added the key? Test the connection now")
            .default(true)
            .interact()?
    {
        return run_probe(env, &profile, None);
    }
    Ok(ExitCode::SUCCESS)
}

fn default_comment(id: &str) -> String {
    let user = std::env::var("USER").unwrap_or_else(|_| "user".into());
    let host = std::fs::read_to_string("/etc/hostname").map(|h| h.trim().to_string()).unwrap_or_default();
    if host.is_empty() {
        format!("{user}-{id}")
    } else {
        format!("{user}@{host}-{id}")
    }
}
