//! Replacing a profile's key without locking oneself out. The new key lies next to the old one
//! (`Profile::next_key`) while it is added to accounts and servers one by one, which can take days;
//! everything keeps using the old key until [`finish`] switches over and archives it.

use std::path::Path;
use std::time::{SystemTime, UNIX_EPOCH};

use serde::{Deserialize, Serialize};

use crate::archive::{self, ArchiveResult};
use crate::keygen::{self, GenerateOptions, KeyInfo};
use crate::model::{Config, KeyRef, Profile};
use crate::{history, provider, store, Env, Error, Result};

/// The new key of a running rotation and how far it got.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[cfg_attr(feature = "specta", derive(specta::Type))]
pub struct Rotation {
    pub key: KeyInfo,
    /// Tests with the new key, in host order (hosts not tested yet are missing).
    pub host_tests: Vec<history::LastTest>,
}

/// The profile as it will be: the same uses with the new key. Its id is one no real profile can
/// have ([`store::is_valid_id`]), so test results of the new key are kept apart.
pub fn next_profile(profile: &Profile) -> Result<Profile> {
    let key = profile.next_key.clone().ok_or_else(|| Error::NoRotation(profile.id.clone()))?;
    Ok(Profile { id: next_id(&profile.id), key, next_key: None, ..profile.clone() })
}

pub(crate) fn next_id(id: &str) -> String {
    format!("{id}+next")
}

/// The name the new key is tested under: no `Host` block matches it.
const TEST_NAME: &str = "keybund-new-key";

/// What of a `Host` block describes the way to the server and how to talk to it, not the login key.
const WAY: [&str; 14] = [
    "hostname",
    "user",
    "port",
    "proxyjump",
    "proxycommand",
    "hostkeyalias",
    "userknownhostsfile",
    "globalknownhostsfile",
    "hostkeyalgorithms",
    "pubkeyacceptedalgorithms",
    "kexalgorithms",
    "ciphers",
    "macs",
    "bindaddress",
];

/// `target` (`[user@]name`) without the old key. Its `Host` block still names that one, and ssh
/// tries keys from the agent before all others (sshconnect2.c, pubkey_prepare): the login would
/// succeed with the old key and say nothing about the new one. So the test uses a name no block
/// matches and takes from the block (`ssh -G`) everything but the key.
///
/// `None` if `profile` is not a [`next_profile`] or ssh cannot resolve the name.
pub(crate) fn without_old_key(env: &Env, profile: &Profile, target: &str) -> Option<(Vec<String>, String)> {
    if !profile.id.ends_with(&next_id("")) {
        return None;
    }
    let (user, name) = target.rsplit_once('@').map_or((None, target), |(u, n)| (Some(u), n));
    let (block, plain) = (env.ssh_g(name)?, env.ssh_g(TEST_NAME)?);
    let options = block
        .lines()
        .filter(|l| !plain.lines().any(|p| p == *l))
        .filter_map(|l| l.split_once(' '))
        .filter(|(key, _)| WAY.contains(key))
        .flat_map(|(key, value)| ["-o".to_string(), format!("{key}={value}")])
        .collect();
    Some((options, user.map_or(TEST_NAME.to_string(), |u| format!("{u}@{TEST_NAME}"))))
}

/// The state of a running rotation, `None` without one.
pub fn state(env: &Env, profile: &Profile) -> Option<Rotation> {
    let next = next_profile(profile).ok()?;
    Some(Rotation {
        key: keygen::key_info(env, &next.key),
        host_tests: history::host_tests(&history::load(env), &next),
    })
}

/// `~/.ssh/acme-2026-12_ed25519` next to the old key; a second one in that month gets a number.
fn new_path(env: &Env, profile: &Profile) -> String {
    let old = env.expand(&profile.key.path);
    let dir = old.parent().unwrap_or(Path::new("/"));
    let now = SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0);
    let month = &keygen::format_date(now)[..7];
    let free = |name: &str| {
        let taken = |dir: &Path| dir.join(name).exists() || dir.join(format!("{name}.pub")).exists();
        !taken(dir) && !taken(&env.ssh_archive_dir())
    };
    let name = (1..)
        .map(|n| match n {
            1 => format!("{}-{month}_ed25519", profile.id),
            n => format!("{}-{month}-{n}_ed25519", profile.id),
        })
        .find(|name| free(name))
        .expect("an endless iterator");
    env.contract(&dir.join(name))
}

/// Creates the new key. Nothing uses it yet.
pub fn start(env: &Env, config: &mut Config, id: &str, passphrase: Option<String>) -> Result<()> {
    let profile = config.profile(id)?;
    if profile.archived {
        return Err(Error::Archived(id.to_string()));
    }
    if profile.next_key.is_some() {
        return Err(Error::RotationRunning(id.to_string()));
    }
    let path = new_path(env, profile);
    let comment = keygen::key_info(env, &profile.key).comment.unwrap_or_else(|| id.to_string());
    let mut after = config.clone();
    after.profile_mut(id)?.next_key = Some(KeyRef { path: path.clone(), comment: Some(comment.clone()) });
    store::validate_in(env, &after)?;
    keygen::generate(env, &GenerateOptions { path: path.clone(), comment, passphrase })?;
    if let Err(e) = store::save(env, &after) {
        remove_pair(env, &path);
        return Err(e);
    }
    *config = after;
    Ok(())
}

/// Gives up: the new key is deleted again, unless another entry has taken it over meanwhile.
pub fn cancel(env: &Env, config: &mut Config, id: &str) -> Result<()> {
    let next = next_profile(config.profile(id)?)?;
    let mut after = config.clone();
    after.profile_mut(id)?.next_key = None;
    store::save(env, &after)?;
    *config = after;
    history::forget(env, &next.id)?;
    if !archive::is_used(env, config, &env.expand(&next.key.path)) {
        archive::drop_from_agent(env, &next.key.path);
        remove_pair(env, &next.key.path);
    }
    Ok(())
}

/// Makes the new key the profile's key and moves the old one to the archive. Configs are updated by
/// the next apply.
pub fn finish(env: &Env, config: &mut Config, id: &str) -> Result<ArchiveResult> {
    let profile = config.profile(id)?;
    let next = next_profile(profile)?;
    let old = profile.key.clone();
    let remove_key_urls = profile.hosts.iter().filter_map(|h| provider::keys_url(h.provider, &h.hostname)).collect();
    let shared = config.active_profiles().any(|p| p.id != id && p.key.path == old.path);
    let mut after = config.clone();
    let changed = after.profile_mut(id)?;
    changed.key = next.key;
    changed.next_key = None;
    store::validate_in(env, &after)?;

    let (key_path, moves) =
        if shared { (old.path.clone(), Vec::new()) } else { archive::moves_into_archive(env, &old)? };
    if !shared {
        archive::follow_key(env, &mut after, &old.path, &key_path);
    }
    archive::move_files(&moves)?;
    if let Err(e) = store::save(env, &after) {
        archive::move_back(&moves);
        return Err(e);
    }
    *config = after;
    history::rename(env, &next.id, id)?;
    if !shared {
        archive::drop_from_agent(env, &key_path);
    }
    Ok(ArchiveResult { key_path, remove_key_urls })
}

fn remove_pair(env: &Env, path: &str) {
    let private = env.expand(path);
    let _ = std::fs::remove_file(archive::with_pub(&private));
    let _ = std::fs::remove_file(private);
}
