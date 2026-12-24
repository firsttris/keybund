//! Offboarding: archive a profile's key and stop generating its configs; bring it back or delete it.

use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

use crate::model::Config;
use crate::{fsutil, provider, store, Env, Error, Result};

#[derive(Debug, Clone, Serialize, Deserialize)]
#[cfg_attr(feature = "specta", derive(specta::Type))]
pub struct ArchiveResult {
    /// New location of the private key.
    pub key_path: String,
    /// Pages where the key should be removed at the provider.
    pub remove_key_urls: Vec<String>,
}

/// Moves the key pair to `~/.ssh/archive/`, marks the profile archived and
/// saves `profiles.toml`. Configs are updated by the next apply.
pub fn archive(env: &Env, config: &mut Config, id: &str) -> Result<ArchiveResult> {
    let profile = config.profile(id)?;
    if profile.archived {
        return Err(Error::Archived(id.to_string()));
    }
    let archive_dir = env.ssh_archive_dir();
    fsutil::ensure_dir(&archive_dir, Some(0o700))?;
    let src = env.expand(&profile.key.path);
    let file_name = src.file_name().ok_or_else(|| Error::KeyMissing(profile.key.path.clone()))?;
    let dst = archive_dir.join(file_name);
    let dst_pub = with_pub(&dst);
    if dst.exists() || dst_pub.exists() {
        return Err(Error::KeyExists(env.contract(&dst)));
    }
    let remove_key_urls: Vec<String> =
        profile.hosts.iter().filter_map(|h| provider::keys_url(h.provider, &h.hostname)).collect();
    // Another active key entry uses the same file: it stays where it is.
    let shared = config.active_profiles().any(|p| p.id != id && p.key.path == profile.key.path);

    // Check the result before anything is moved, so a refusal leaves no half-done archive.
    let mut after = config.clone();
    {
        let p = after.profile_mut(id)?;
        p.archived = true;
    }
    if after.default_profile.as_deref() == Some(id) {
        after.default_profile = None;
    }
    store::validate(&after)?;

    if shared {
        let key_path = profile.key.path.clone();
        *config = after;
        store::save(env, config)?;
        crate::history::forget(env, id)?;
        return Ok(ArchiveResult { key_path, remove_key_urls });
    }

    let src_pub = env.expand(&profile.key.pub_path());
    let known_hosts = env.expand(&crate::render::profile_known_hosts(id));
    let known_hosts_dst = archive_dir.join(format!("known_hosts-{id}"));
    // Everything that moves, so a failed save can put it back.
    let moves: Vec<(PathBuf, PathBuf)> =
        [(src.clone(), dst.clone()), (src_pub.clone(), dst_pub.clone()), (known_hosts, known_hosts_dst)]
            .into_iter()
            .filter(|(from, _)| from.exists())
            .collect();
    for (from, to) in &moves {
        std::fs::rename(from, to).map_err(|e| Error::io(from, e))?;
    }

    let key_path = env.contract(&dst);
    let was_default = config.default_profile.as_deref() == Some(id);
    let before = config.clone();
    let profile = config.profile_mut(id)?;
    profile.key.path = key_path.clone();
    profile.archived = true;
    if was_default {
        config.default_profile = None;
    }
    if let Err(e) = store::save(env, config) {
        move_back(&moves);
        *config = before;
        return Err(e);
    }
    crate::history::forget(env, id)?;
    // The agent may still hold the key (AddKeysToAgent); until it is dropped,
    // plain `ssh host` would keep offering it. Best effort: no agent, no harm.
    if dst_pub.exists() {
        let mut cmd = env.command("ssh-add");
        cmd.arg("-d").arg(&dst_pub).stdin(std::process::Stdio::null());
        let _ = cmd.output();
    }
    Ok(ArchiveResult { key_path, remove_key_urls })
}

/// Undoes [`archive`]: the key pair and its known_hosts file go back, the profile is active again
/// with every use it had. The archive does not say where the key was, so it goes into the folder
/// for new keys. Configs are updated by the next apply.
pub fn restore(env: &Env, config: &mut Config, id: &str) -> Result<String> {
    let profile = config.profile(id)?;
    if !profile.archived {
        return Err(Error::NotArchived(id.to_string()));
    }
    let src = env.expand(&profile.key.path);
    if !src.exists() {
        return Err(Error::KeyMissing(profile.key.path.clone()));
    }
    let mut after = config.clone();
    let mut moves = Vec::new();
    // A key file shared with another entry never went into the archive.
    if src.starts_with(env.ssh_archive_dir()) {
        let file_name = src.file_name().ok_or_else(|| Error::KeyMissing(profile.key.path.clone()))?;
        let dst = env.expand(&config.settings.keys_dir).join(file_name);
        let dst_pub = with_pub(&dst);
        if dst.exists() || dst_pub.exists() {
            return Err(Error::KeyExists(env.contract(&dst)));
        }
        after.profile_mut(id)?.key.path = env.contract(&dst);
        moves.push((with_pub(&src), dst_pub));
        moves.push((src, dst));
        let known_hosts = env.expand(&crate::render::profile_known_hosts(id));
        if !known_hosts.exists() {
            moves.push((env.ssh_archive_dir().join(format!("known_hosts-{id}")), known_hosts));
        }
    }
    after.profile_mut(id)?.archived = false;
    // Meanwhile another key may have taken a folder or an alias.
    store::validate_in(env, &after)?;
    moves.retain(|(from, _)| from.exists());
    for dir in moves.iter().filter_map(|(_, to)| to.parent()) {
        fsutil::ensure_dir(dir, dir.starts_with(env.ssh_dir()).then_some(0o700))?;
    }
    for (i, (from, to)) in moves.iter().enumerate() {
        if let Err(e) = std::fs::rename(from, to) {
            move_back(&moves[..i]);
            return Err(Error::io(from, e));
        }
    }
    if let Err(e) = store::save(env, &after) {
        move_back(&moves);
        return Err(e);
    }
    *config = after;
    Ok(config.profile(id)?.key.path.clone())
}

/// Deletes an archived profile for good, with its files in the archive. A key file outside the
/// archive is shared with another entry and stays.
pub fn delete(env: &Env, config: &mut Config, id: &str) -> Result<()> {
    let profile = config.profile(id)?;
    if !profile.archived {
        return Err(Error::NotArchived(id.to_string()));
    }
    let key = env.expand(&profile.key.path);
    let shared = config.profiles.iter().any(|p| p.id != id && p.key.path == profile.key.path);
    let mut files = vec![env.ssh_archive_dir().join(format!("known_hosts-{id}"))];
    if key.starts_with(env.ssh_archive_dir()) && !shared {
        files.push(with_pub(&key));
        files.push(key);
    }
    let mut after = config.clone();
    after.profiles.retain(|p| p.id != id);
    store::save(env, &after)?;
    *config = after;
    for file in files {
        match std::fs::remove_file(&file) {
            Err(e) if e.kind() != std::io::ErrorKind::NotFound => return Err(Error::io(&file, e)),
            _ => {}
        }
    }
    Ok(())
}

fn with_pub(key: &Path) -> PathBuf {
    let mut path = key.as_os_str().to_os_string();
    path.push(".pub");
    path.into()
}

fn move_back(moves: &[(PathBuf, PathBuf)]) {
    for (from, to) in moves {
        let _ = std::fs::rename(to, from);
    }
}
