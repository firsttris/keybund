//! Taking Keybund's settings to another computer: one file with every key
//! entry (servers, accounts, folders, identities) and the preferences.
//!
//! The file is `profiles.toml` with a version line. The SSH keys themselves
//! are not in it – Keybund never reads a private key – so an entry may
//! arrive before its key file: it is imported as it is, and the key page and
//! the doctor say where the file belongs.

use std::path::Path;

use serde::{Deserialize, Serialize};

use crate::model::{Config, Profile};
use crate::{fsutil, history, store, Env, Error, Result};

/// Written into the file; a newer Keybund that changes the format raises it.
const VERSION: i64 = 1;
const VERSION_KEY: &str = "keybund_export";

/// What an entry of the file means for this computer.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "specta", derive(specta::Type))]
#[serde(rename_all = "lowercase")]
pub enum TransferState {
    New,
    /// The same entry is here already.
    Same,
    /// An entry with this id is here, with other values; importing replaces it.
    Different,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "specta", derive(specta::Type))]
pub struct TransferItem {
    pub profile: Profile,
    pub state: TransferState,
    /// The key file is on this computer; if not, it has to be copied to `profile.key.path`.
    pub key_exists: bool,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "specta", derive(specta::Type))]
pub struct Transferred {
    pub ids: Vec<String>,
    /// Key files of imported entries that are not on this computer yet.
    pub missing_keys: Vec<String>,
}

/// The content of the export file.
pub fn export(env: &Env) -> Result<String> {
    let mut config = store::load(env)?;
    // A key replacement in progress is finished on this computer; its new key has no place elsewhere.
    config.profiles.iter_mut().for_each(|p| p.next_key = None);
    Ok(format!(
        "# Keybund settings for another computer: `keybund import <file>` or Settings in the app.\n\
         # Contains no SSH keys; copy those from ~/.ssh yourself.\n\
         {VERSION_KEY} = {VERSION}\n{}",
        store::to_toml(&config)
    ))
}

/// Writes the export file, readable only by the user: it names servers and accounts.
pub fn export_to(env: &Env, path: &Path) -> Result<()> {
    fsutil::atomic_write(path, &export(env)?, Some(0o600))
}

fn read(path: &Path) -> Result<Config> {
    parse(&std::fs::read_to_string(path).map_err(|e| Error::io(path, e))?)
}

/// Accepts an export and a plain `profiles.toml`.
fn parse(text: &str) -> Result<Config> {
    // Only the message, not the quoted line: it could be a private key picked by mistake.
    let table: toml::Table = text.parse().map_err(|e: toml::de::Error| Error::NotAnExport(e.message().into()))?;
    if table.get(VERSION_KEY).and_then(toml::Value::as_integer).is_some_and(|v| v > VERSION) {
        return Err(Error::ExportTooNew);
    }
    if !table.contains_key("profile") {
        return Err(Error::NotAnExport("[[profile]]".into()));
    }
    let config = store::parse(text).map_err(|e| match e {
        Error::ConfigParse(detail) => Error::NotAnExport(detail),
        e => e,
    })?;
    store::validate(&config)?;
    let profiles = config.profiles.into_iter().map(|p| Profile { next_key: None, ..p }).collect();
    Ok(Config { profiles, ..config })
}

fn item(env: &Env, here: &Config, profile: Profile) -> TransferItem {
    let state = match here.profile(&profile.id) {
        Err(_) => TransferState::New,
        Ok(p) if Profile { next_key: None, ..p.clone() } == profile => TransferState::Same,
        Ok(_) => TransferState::Different,
    };
    TransferItem { key_exists: env.expand(&profile.key.path).exists(), state, profile }
}

/// The entries of the file, compared with this computer. Writes nothing.
pub fn preview(env: &Env, path: &Path) -> Result<Vec<TransferItem>> {
    let here = store::load(env)?;
    Ok(read(path)?.profiles.into_iter().map(|p| item(env, &here, p)).collect())
}

/// Adds or replaces the entries `ids` and saves `profiles.toml`; the caller
/// applies the configs. The preferences and the default key of the file
/// count only where this computer has none of its own yet.
pub fn import(env: &Env, path: &Path, ids: &[String]) -> Result<Transferred> {
    let file = read(path)?;
    let mut config = store::load(env)?;
    if config.profiles.is_empty() {
        config.settings = file.settings.clone();
    }
    let mut replaced = Vec::new();
    let mut done = Transferred { ids: Vec::new(), missing_keys: Vec::new() };
    for id in ids {
        let mut profile = file.profile(id)?.clone();
        profile.next_key = config.profile(id).ok().and_then(|p| p.next_key.clone());
        if !env.expand(&profile.key.path).exists() && !done.missing_keys.contains(&profile.key.path) {
            done.missing_keys.push(profile.key.path.clone());
        }
        match config.profile_mut(id) {
            Ok(slot) => replaced.push((std::mem::replace(slot, profile.clone()), profile)),
            Err(_) => config.profiles.push(profile),
        }
        done.ids.push(id.clone());
    }
    if config.default_profile.is_none() {
        config.default_profile = file.default_profile.filter(|d| ids.contains(d));
    }
    store::save_without_keys(env, &config)?;
    for (before, after) in &replaced {
        history::forget_changed_hosts(env, before, after)?;
    }
    Ok(done)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::{HostEntry, KeyRef, Settings};

    fn computer() -> (tempfile::TempDir, Env) {
        let dir = tempfile::tempdir().unwrap();
        let env = Env::with_home(dir.path().canonicalize().unwrap());
        std::fs::create_dir_all(env.ssh_dir()).unwrap();
        (dir, env)
    }

    fn entry(id: &str, address: &str) -> Profile {
        Profile {
            id: id.into(),
            name: id.to_uppercase(),
            key: KeyRef { path: format!("~/.ssh/{id}"), comment: None },
            folders: vec![format!("~/dev/{id}/")],
            hosts: vec![HostEntry { alias: Some(format!("{id}-srv")), hostname: address.into(), ..Default::default() }],
            ..Default::default()
        }
    }

    fn save(env: &Env, config: &Config) {
        for p in &config.profiles {
            std::fs::write(env.expand(&p.key.path), "x").unwrap();
        }
        store::save(env, config).unwrap();
    }

    fn ids(list: &[&str]) -> Vec<String> {
        list.iter().map(|s| s.to_string()).collect()
    }

    /// Everything arrives unchanged, also before the key files do; once they
    /// are copied nothing else is needed.
    #[test]
    fn a_new_computer_ends_up_the_same() {
        let (_a, old) = computer();
        let mut archived = entry("done", "10.0.0.3");
        archived.archived = true;
        let config = Config {
            default_profile: Some("a".into()),
            profiles: vec![entry("a", "10.0.0.1"), entry("b", "10.0.0.2"), archived],
            settings: Settings { projects_dir: "~/work".into(), ..Default::default() },
        };
        save(&old, &config);
        let file = old.home.join("export.toml");
        export_to(&old, &file).unwrap();
        #[cfg(unix)]
        assert_eq!(fsutil::mode(&file), Some(0o600));

        let (_b, new) = computer();
        let items = preview(&new, &file).unwrap();
        assert!(items.iter().all(|i| i.state == TransferState::New && !i.key_exists));
        std::fs::write(new.ssh_dir().join("b"), "x").unwrap();
        let done = import(&new, &file, &ids(&["a", "b", "done"])).unwrap();
        assert_eq!(done.missing_keys, ["~/.ssh/a", "~/.ssh/done"]);
        assert_eq!(store::load(&new).unwrap(), config);
        crate::apply::apply_config(&new, &config).unwrap();
        // Later changes do not trip over the missing file either.
        store::save(&new, &config).unwrap();
        assert!(preview(&new, &file).unwrap().iter().all(|i| i.state == TransferState::Same));
    }

    #[test]
    fn what_is_here_stays_unless_chosen() {
        let (_a, old) = computer();
        let there = Config {
            default_profile: Some("b".into()),
            profiles: vec![entry("a", "10.0.0.9"), entry("b", "10.0.0.2")],
            settings: Settings { projects_dir: "~/work".into(), ..Default::default() },
        };
        save(&old, &there);
        let file = old.home.join("export.toml");
        export_to(&old, &file).unwrap();

        let (_b, new) = computer();
        save(
            &new,
            &Config { default_profile: Some("a".into()), profiles: vec![entry("a", "10.0.0.1")], ..Default::default() },
        );
        let states: Vec<_> = preview(&new, &file).unwrap().into_iter().map(|i| i.state).collect();
        assert_eq!(states, [TransferState::Different, TransferState::New]);
        import(&new, &file, &ids(&["b"])).unwrap();
        let now = store::load(&new).unwrap();
        assert_eq!(now.profiles, [entry("a", "10.0.0.1"), entry("b", "10.0.0.2")]);
        assert_eq!((now.default_profile.as_deref(), now.settings.projects_dir.as_str()), (Some("a"), "~/dev"));
        import(&new, &file, &ids(&["a"])).unwrap();
        assert_eq!(store::load(&new).unwrap().profiles[0], entry("a", "10.0.0.9"));
    }

    /// A clash with an entry that stays: nothing is saved.
    #[test]
    fn a_clash_changes_nothing() {
        let (_a, old) = computer();
        let mut same_alias = entry("c", "10.0.0.2");
        same_alias.hosts[0].alias = Some("a-srv".into());
        save(&old, &Config { profiles: vec![same_alias], ..Default::default() });
        let file = old.home.join("export.toml");
        export_to(&old, &file).unwrap();
        let (_b, new) = computer();
        save(&new, &Config { profiles: vec![entry("a", "10.0.0.1")], ..Default::default() });
        assert!(matches!(import(&new, &file, &ids(&["c"])), Err(Error::DuplicateAlias(_))));
        assert_eq!(store::load(&new).unwrap().profiles.len(), 1);
    }

    #[test]
    fn other_files_are_refused() {
        let key = "-----BEGIN OPENSSH PRIVATE KEY-----\nsecretsecret\n";
        let err = parse(key).unwrap_err();
        assert_eq!(err.kind(), "not_an_export");
        assert!(!err.to_string().contains("BEGIN") && !err.to_string().contains("secret"), "{err}");
        assert_eq!(parse("[package]\nname = \"x\"\n").unwrap_err().kind(), "not_an_export");
        assert_eq!(parse("keybund_export = 2\nprofile = 1\n").unwrap_err().kind(), "export_too_new");
        // Values are checked like in profiles.toml: no way to smuggle in ssh directives.
        let bad = "[[profile]]\nid = \"a\"\nname = \"A\"\nkey = { path = \"~/.ssh/a\" }\n[[profile.host]]\nhostname = \"x\\nProxyCommand y\"\n";
        assert_eq!(parse(bad).unwrap_err().kind(), "invalid_value");
    }
}
