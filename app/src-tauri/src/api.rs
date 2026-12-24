//! Everything the GUI can do, as plain functions over an [`Env`]. The Tauri
//! commands in `commands.rs` are thin wrappers around these, so the logic is
//! testable without a window.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};
use specta::Type;

use keybund_core::apply::{self, ApplyReport, Plan};
use keybund_core::clone::{self, RepoUrl};
use keybund_core::gitenv::GlobalIdentity;
use keybund_core::hostkeys::{self, HostKeyCheck};
use keybund_core::import::{self, ImportProposal, SkippedBlock};
use keybund_core::keygen::{self, GenerateOptions, ImportCandidate, KeyInfo};
use keybund_core::model::{Config, HostEntry, KeyRef, Profile, Provider, Settings};
use keybund_core::probe::{self, ProbeResult};
use keybund_core::remotes::{self, HttpsRepo, RepoRemote};
use keybund_core::rotate::{self, Rotation};
use keybund_core::transfer::{self, TransferItem, Transferred};
use keybund_core::uninstall::{self, UninstallOptions, UninstallPreview};
use keybund_core::{archive, keyinstall, msg, passphrase, provider, store, update, Env, Error, Msg};

/// Error as the frontend sees it: a stable kind plus the message key the
/// frontend translates.
#[derive(Debug, Clone, Serialize, Deserialize, Type)]
pub struct CmdError {
    pub kind: String,
    pub message: Msg,
}

impl From<Error> for CmdError {
    fn from(e: Error) -> Self {
        CmdError { kind: e.kind().to_string(), message: e.msg() }
    }
}

impl CmdError {
    /// An unexpected failure with a technical detail (a crashed thread, an OS error).
    pub fn other(detail: impl Into<String>) -> Self {
        CmdError { kind: "other".into(), message: msg!("error_other", detail = detail.into()) }
    }

    /// The key has no host or server with that name.
    pub fn no_such_host(id: &str, host: &str) -> Self {
        CmdError { kind: "no_host".into(), message: msg!("error_noSuchHost", id = id, host = host) }
    }
}

pub type CmdResult<T> = Result<T, CmdError>;

/// GUI commands run on parallel threads; changes to `profiles.toml` and the
/// configs must not interleave (load → change → save → apply). The file
/// lock also keeps the CLI out while the app writes, and vice versa.
static WRITES: std::sync::Mutex<()> = std::sync::Mutex::new(());

pub struct WriteGuard {
    _mem: std::sync::MutexGuard<'static, ()>,
    _file: store::WriteLock,
}

pub fn writing(env: &Env) -> CmdResult<WriteGuard> {
    let mem = WRITES.lock().unwrap_or_else(|e| e.into_inner());
    Ok(WriteGuard { _mem: mem, _file: store::lock(env)? })
}

#[derive(Debug, Clone, Serialize, Deserialize, Type)]
pub struct HostLink {
    pub host: String,
    pub provider: Provider,
    pub url: String,
}

pub use keybund_core::history::LastTest;

#[derive(Debug, Clone, Serialize, Deserialize, Type)]
pub struct ProfileView {
    pub profile: Profile,
    pub key: KeyInfo,
    pub is_default: bool,
    pub add_key_urls: Vec<HostLink>,
    /// The key's summary: a failing host if any, else the latest test.
    pub last_test: Option<LastTest>,
    /// The last test of each host, in host order (hosts never tested are missing).
    pub host_tests: Vec<LastTest>,
    /// The key that is about to replace this one.
    pub rotation: Option<Rotation>,
    /// The key is loaded in ssh-agent (`None`: no agent running).
    pub in_agent: Option<bool>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Type)]
pub struct ProfilesView {
    pub default_profile: Option<String>,
    pub profiles: Vec<ProfileView>,
    /// Number of config files that differ from what Keybund would write.
    pub pending_changes: u32,
    /// Profiles that could be taken over from `~/.ssh/config`.
    pub import_available: u32,
    /// When Keybund last wrote its configs (milliseconds since the epoch).
    pub last_applied: Option<f64>,
    /// Name and e-mail from `~/.gitconfig`, used where a key sets none.
    pub global_identity: GlobalIdentity,
}

pub fn profile_view(env: &Env, config: &Config, p: &Profile, tests: &BTreeMap<String, LastTest>) -> ProfileView {
    ProfileView {
        profile: p.clone(),
        key: keygen::key_info(env, &p.key),
        is_default: config.default_profile.as_deref() == Some(p.id.as_str()),
        add_key_urls: p
            .hosts
            .iter()
            .filter_map(|h| {
                provider::add_key_url(h.provider, &h.hostname).map(|url| HostLink {
                    host: h.hostname.clone(),
                    provider: h.provider,
                    url,
                })
            })
            .collect(),
        last_test: keybund_core::history::summary(tests, p),
        host_tests: keybund_core::history::host_tests(tests, p),
        rotation: rotate::state(env, p),
        in_agent: None,
    }
}

/// Modification time of Keybund's newest generated file.
fn last_applied(env: &Env) -> Option<f64> {
    [env.ssh_keybund_conf(), env.index_gitconfig()]
        .iter()
        .filter_map(|p| std::fs::metadata(p).and_then(|m| m.modified()).ok())
        .max()
        .and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok())
        .map(|d| d.as_millis() as f64)
}

pub fn load_profiles(env: &Env) -> CmdResult<ProfilesView> {
    let tests = keybund_core::history::load(env);
    let config = store::load(env)?;
    let pending_changes = apply::plan(env, &config).map(|p| p.changes.len() as u32).unwrap_or(0);
    let import_available = import::proposals_for(env).map(|p| p.len() as u32).unwrap_or(0);
    let agent = keybund_core::which::agent_fingerprints(env);
    Ok(ProfilesView {
        default_profile: config.default_profile.clone(),
        profiles: config
            .profiles
            .iter()
            .map(|p| {
                let mut view = profile_view(env, &config, p, &tests);
                view.in_agent = match (&agent, &view.key.fingerprint) {
                    (Some(loaded), Some(fp)) => Some(loaded.contains(fp)),
                    _ => None,
                };
                view
            })
            .collect(),
        pending_changes,
        import_available,
        last_applied: last_applied(env),
        global_identity: keybund_core::gitenv::global_identity(env),
    })
}

/// Suggestions for a new project, derived from its name.
#[derive(Debug, Clone, Serialize, Deserialize, Type)]
pub struct ProfileDefaults {
    pub id: String,
    pub key_path: String,
    pub folder: String,
    pub key_comment: String,
    pub key_exists: bool,
    pub id_taken: bool,
}

pub fn profile_defaults(env: &Env, name: &str, user: &str, hostname: &str) -> CmdResult<ProfileDefaults> {
    let config = store::load(env)?;
    let id = store::slugify(name);
    let key_path = config.settings.key_path(&id);
    let comment = if hostname.is_empty() { format!("{user}-{id}") } else { format!("{user}@{hostname}-{id}") };
    Ok(ProfileDefaults {
        key_exists: env.expand(&key_path).exists(),
        id_taken: config.profiles.iter().any(|p| p.id == id),
        folder: config.settings.project_folder(&id),
        key_comment: comment,
        key_path,
        id,
    })
}

/// How the key of a new project is obtained.
#[derive(Debug, Clone, Serialize, Deserialize, Type)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum KeyChoice {
    Generate { comment: String, passphrase: Option<String> },
    Existing { path: String },
}

#[derive(Debug, Clone, Serialize, Deserialize, Type)]
pub struct NewProject {
    pub profile: Profile,
    pub key: KeyChoice,
    pub make_default: bool,
}

fn normalized(env: &Env, mut profile: Profile) -> Profile {
    profile.id = profile.id.trim().to_string();
    profile.name = profile.name.trim().to_string();
    profile.folders =
        profile.folders.iter().filter(|f| !f.trim().is_empty()).map(|f| store::normalize_folder(env, f)).collect();
    for h in &mut profile.hosts {
        // ssh matches `Host` patterns case-sensitively against what was typed;
        // names are stored in lower case so `ssh nas` and `ssh NAS.local` agree.
        h.hostname = h.hostname.trim().to_lowercase();
        h.alias = h.alias.take().map(|a| a.trim().to_lowercase()).filter(|a| !a.is_empty());
        // Written without the blanks people put after the commas; ssh would not accept them.
        h.proxy_jump = h.proxy_jump.take().map(|j| j.split_whitespace().collect()).filter(|j: &String| !j.is_empty());
        h.user = h.user.take().map(|u| u.trim().to_string()).filter(|u| !u.is_empty());
    }
    profile
}

fn with_new_profile(env: &Env, project: &NewProject) -> CmdResult<Config> {
    let mut config = store::load(env)?;
    if config.profiles.iter().any(|p| p.id == project.profile.id) {
        return Err(Error::DuplicateId(project.profile.id.clone()).into());
    }
    let mut profile = normalized(env, project.profile.clone());
    if let KeyChoice::Existing { path } = &project.key {
        profile.key = KeyRef { path: env.contract(&env.expand(path)), comment: None };
    }
    config.profiles.push(profile);
    // Only on request: a standard key replaces ssh's own key choice (and an own
    // core.sshCommand) for every repo outside the git folders.
    if project.make_default {
        config.default_profile = Some(project.profile.id.clone());
    }
    store::validate_in(env, &config)?;
    Ok(config)
}

/// The config changes a new project would cause, without writing anything.
pub fn preview_new_project(env: &Env, project: &NewProject) -> CmdResult<Plan> {
    let config = with_new_profile(env, project)?;
    Ok(apply::plan(env, &config)?)
}

#[derive(Debug, Clone, Serialize, Deserialize, Type)]
pub struct CreatedProject {
    pub profile: ProfileView,
    pub report: ApplyReport,
    pub public_key: String,
    /// Why the provider page could not be opened, if it was requested.
    pub open_error: Option<Msg>,
}

/// Creates the key (if requested), the project folders and the profile,
/// then writes all configs.
pub fn create_project(env: &Env, project: &NewProject) -> CmdResult<CreatedProject> {
    let _write = writing(env)?;
    let mut config = with_new_profile(env, project)?;
    let id = project.profile.id.clone();
    let mut generated = None;
    if let KeyChoice::Generate { comment, passphrase } = &project.key {
        let path = config.profile(&id)?.key.path.clone();
        keygen::generate(
            env,
            &GenerateOptions { path: path.clone(), comment: comment.clone(), passphrase: passphrase.clone() },
        )?;
        config.profile_mut(&id)?.key.comment = Some(comment.clone());
        generated = Some(path);
    }
    // Saved before any folder is created; a refused save takes a key just
    // generated away again, so nothing is left behind.
    if let Err(e) = store::save(env, &config) {
        if let Some(path) = generated {
            let private = env.expand(&path);
            let _ = std::fs::remove_file(&private);
            let _ = std::fs::remove_file(format!("{}.pub", private.display()));
        }
        return Err(e.into());
    }
    for folder in &config.profile(&id)?.folders {
        let path = env.expand(folder);
        std::fs::create_dir_all(&path).map_err(|e| CmdError::other(format!("{folder}: {e}")))?;
    }
    let report = apply::apply_config(env, &config)?;
    let profile = config.profile(&id)?;
    Ok(CreatedProject {
        profile: profile_view(env, &config, profile, &keybund_core::history::load(env)),
        report,
        public_key: keygen::read_public(env, &profile.key)?.line(),
        open_error: None,
    })
}

/// Saves `profiles.toml` and writes the configs right away, so a change in
/// the GUI takes effect without an extra step (user files get a one-time
/// backup before the first write).
fn save_and_apply(env: &Env, config: &Config) -> CmdResult<ApplyReport> {
    store::save(env, config)?;
    Ok(apply::apply_config(env, config)?)
}

/// Saves changes to an existing key (the id cannot change) and applies them.
pub fn update_profile(env: &Env, profile: Profile) -> CmdResult<ProfileView> {
    let _write = writing(env)?;
    let mut config = store::load(env)?;
    let profile = normalized(env, profile);
    let slot = config.profile_mut(&profile.id)?;
    let before = std::mem::replace(slot, profile.clone());
    store::save(env, &config)?;
    keybund_core::history::forget_changed_hosts(env, &before, &profile)?;
    apply::apply_config(env, &config)?;
    Ok(profile_view(env, &config, &profile, &keybund_core::history::load(env)))
}

fn with_host(env: &Env, id: &str, host: HostEntry) -> CmdResult<Config> {
    let mut config = store::load(env)?;
    let profile = config.profile_mut(id)?;
    let host = normalized(env, Profile { hosts: vec![host], ..Default::default() }).hosts.remove(0);
    profile.hosts.push(host);
    store::validate(&config)?;
    Ok(config)
}

/// The config changes from adding a server to an existing profile (e.g.
/// "this server with my private key"), without writing anything.
pub fn preview_add_host(env: &Env, id: &str, host: HostEntry) -> CmdResult<Plan> {
    Ok(apply::plan(env, &with_host(env, id, host)?)?)
}

/// Adds the server to the profile and writes the configs.
pub fn add_host(env: &Env, id: &str, host: HostEntry) -> CmdResult<ProfileView> {
    let _write = writing(env)?;
    let config = with_host(env, id, host)?;
    save_and_apply(env, &config)?;
    let profile = config.profile(id)?;
    Ok(profile_view(env, &config, profile, &keybund_core::history::load(env)))
}

/// How to open a server from its row.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Type)]
#[serde(rename_all = "lowercase")]
pub enum OpenServer {
    /// `ssh <host>` in the user's terminal.
    Terminal,
    /// `sftp://<host>` in the file manager.
    Files,
}

/// The name ssh knows the server by. Git providers are refused: they offer
/// neither a shell nor sftp; an archived key has no `Host` block any more.
fn server_name(env: &Env, id: &str, host: &str) -> CmdResult<String> {
    let config = store::load(env)?;
    let profile = config.profile(id)?;
    if profile.archived {
        return Err(Error::Archived(id.to_string()).into());
    }
    let server = host_of(profile, Some(host))?;
    if server.provider != Provider::Generic {
        return Err(CmdError::no_such_host(id, host));
    }
    Ok(server.target_name().to_string())
}

/// Opens a server in the terminal or the file manager.
pub fn open_server(env: &Env, id: &str, host: &str, how: OpenServer) -> CmdResult<()> {
    let name = server_name(env, id, host)?;
    match how {
        OpenServer::Terminal => keybund_core::desktop::open_terminal(&name)?,
        OpenServer::Files => keybund_core::desktop::open_files(&name)?,
    }
    Ok(())
}

fn host_of<'a>(profile: &'a Profile, host: Option<&str>) -> CmdResult<&'a HostEntry> {
    match host {
        Some(name) => profile
            .hosts
            .iter()
            .find(|h| h.target_name() == name || h.hostname == name)
            .ok_or_else(|| CmdError::no_such_host(&profile.id, name)),
        None => Ok(profile.hosts.first().ok_or_else(|| Error::NoHost(profile.id.clone()))?),
    }
}

/// Before a connection: is the host key known? `host` `None` = first host.
pub fn host_key_check(env: &Env, id: &str, host: Option<&str>) -> CmdResult<HostKeyCheck> {
    let config = store::load(env)?;
    let profile = config.profile(id)?;
    Ok(hostkeys::check(env, &config.settings, profile, host_of(profile, host)?)?)
}

/// Stores the host keys the user confirmed.
pub fn trust_host_key(env: &Env, id: &str, host: Option<&str>, fingerprints: &[String]) -> CmdResult<()> {
    // No write lock: this touches known_hosts only, and the scan inside
    // can take seconds – nothing else should wait for it.
    let config = store::load(env)?;
    let profile = config.profile(id)?;
    hostkeys::trust(env, &config.settings, profile, host_of(profile, host)?, fingerprints)?;
    Ok(())
}

pub fn settings(env: &Env) -> CmdResult<Settings> {
    Ok(store::load(env)?.settings)
}

/// Saves the settings and rewrites the configs they affect.
pub fn update_settings(env: &Env, settings: Settings) -> CmdResult<Settings> {
    let _write = writing(env)?;
    let mut config = store::load(env)?;
    config.settings = Settings {
        projects_dir: store::normalize_dir(env, &settings.projects_dir)?,
        keys_dir: store::normalize_dir(env, &settings.keys_dir)?,
        ..settings
    };
    save_and_apply(env, &config)?;
    Ok(config.settings)
}

/// The newer version, if there is one and the user wants to know.
pub fn check_update(env: &Env) -> CmdResult<Option<String>> {
    if !store::load(env)?.settings.check_updates {
        return Ok(None);
    }
    Ok(update::check(env)?)
}

pub fn set_default_profile(env: &Env, id: Option<String>) -> CmdResult<()> {
    let _write = writing(env)?;
    let mut config = store::load(env)?;
    config.default_profile = id;
    save_and_apply(env, &config)?;
    Ok(())
}

pub fn public_key(env: &Env, id: &str, next: bool) -> CmdResult<String> {
    let config = store::load(env)?;
    Ok(keygen::read_public(env, &with_key(&config, id, next)?.key)?.line())
}

pub fn plan_changes(env: &Env) -> CmdResult<Plan> {
    Ok(apply::plan(env, &store::load(env)?)?)
}

/// Applies the current plan, but only if it still matches the diffs the
/// user has seen. Changes made in the GUI are applied right away, so this
/// is for files that were changed outside Keybund.
pub fn apply_changes(env: &Env, expected_diffs: &[String]) -> CmdResult<ApplyReport> {
    let _write = writing(env)?;
    let plan = plan_changes(env)?;
    let current: Vec<&str> = plan.changes.iter().map(|c| c.diff.as_str()).collect();
    if current != expected_diffs.iter().map(String::as_str).collect::<Vec<_>>() {
        return Err(CmdError { kind: "stale_plan".into(), message: msg!("error_stalePreview") });
    }
    Ok(apply::apply(env, &plan)?)
}

pub fn scan_keys(env: &Env) -> CmdResult<Vec<ImportCandidate>> {
    Ok(keygen::scan(env, &store::load(env)?)?)
}

#[derive(Debug, Clone, Serialize, Deserialize, Type)]
pub struct CloneTarget {
    pub profile_id: String,
    pub profile_name: String,
    pub target: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Type)]
pub struct ClonePreview {
    pub repo: RepoUrl,
    /// `true` if `candidates` were matched by host; otherwise all profiles.
    pub matched: bool,
    pub candidates: Vec<CloneTarget>,
}

pub fn clone_preview(env: &Env, url: &str) -> CmdResult<ClonePreview> {
    let config = store::load(env)?;
    let repo = clone::parse_url(url)?;
    let matching = clone::matching_profiles(&config, &repo);
    let matched = !matching.is_empty();
    let profiles: Vec<&Profile> = if matched { matching } else { config.active_profiles().collect() };
    let candidates = profiles
        .into_iter()
        .map(|p| CloneTarget {
            profile_id: p.id.clone(),
            profile_name: p.name.clone(),
            target: clone::target_dir(env, p, &repo).ok().map(|t| env.contract(&t)),
        })
        .collect();
    Ok(ClonePreview { repo, matched, candidates })
}

pub fn clone_repo(env: &Env, url: &str, profile_id: &str, target: Option<String>) -> CmdResult<String> {
    let config = store::load(env)?;
    let profile = config.profile(profile_id)?;
    let target = target.filter(|t| !t.trim().is_empty()).map(|t| env.expand(t.trim()));
    let path = clone::clone(env, profile, url, target)?;
    Ok(env.contract(&path))
}

pub fn https_repos(env: &Env, id: &str) -> CmdResult<Vec<HttpsRepo>> {
    Ok(remotes::https_repos(env, store::load(env)?.profile(id)?))
}

/// Changes the repositories' own config, not Keybund's files: no write lock needed.
pub fn switch_to_ssh(env: &Env, id: &str, chosen: &[RepoRemote]) -> CmdResult<Vec<HttpsRepo>> {
    Ok(remotes::switch_to_ssh(env, store::load(env)?.profile(id)?, chosen)?)
}

pub fn archive_profile(env: &Env, id: &str) -> CmdResult<archive::ArchiveResult> {
    let _write = writing(env)?;
    let mut config = store::load(env)?;
    let result = archive::archive(env, &mut config, id)?;
    apply::apply_config(env, &config)?;
    Ok(result)
}

/// Creates the key that will replace the current one; nothing uses it yet.
/// `old` and `new` are empty for "no passphrase".
pub fn change_passphrase(env: &Env, id: &str, old: &str, new: &str) -> CmdResult<()> {
    // The key must not move into the archive while ssh-keygen rewrites it.
    let _write = writing(env)?;
    Ok(passphrase::change(env, &store::load(env)?.profile(id)?.key, old, new)?)
}

pub fn rotate_start(env: &Env, id: &str, passphrase: Option<String>) -> CmdResult<()> {
    let _write = writing(env)?;
    let mut config = store::load(env)?;
    Ok(rotate::start(env, &mut config, id, passphrase)?)
}

pub fn rotate_cancel(env: &Env, id: &str) -> CmdResult<()> {
    let _write = writing(env)?;
    let mut config = store::load(env)?;
    Ok(rotate::cancel(env, &mut config, id)?)
}

pub fn rotate_finish(env: &Env, id: &str) -> CmdResult<archive::ArchiveResult> {
    let _write = writing(env)?;
    let mut config = store::load(env)?;
    let result = rotate::finish(env, &mut config, id)?;
    apply::apply_config(env, &config)?;
    Ok(result)
}

/// The profile with the key in use, or with the one that will replace it.
fn with_key(config: &Config, id: &str, next: bool) -> CmdResult<Profile> {
    let profile = config.profile(id)?;
    Ok(if next { rotate::next_profile(profile)? } else { profile.clone() })
}

/// Tests the connection to `host` (alias or hostname) or the first host and remembers the result.
pub fn test_connection(env: &Env, id: &str, host: Option<&str>, next: bool) -> CmdResult<ProbeResult> {
    let config = store::load(env)?;
    let profile = with_key(&config, id, next)?;
    let host = host_of(&profile, host)?;
    let result = probe::probe_detached(env, &profile, host)?;
    // Remembered per host (its row) and summed up per key (sidebar, start page).
    keybund_core::history::record(env, &profile.id, host.target_name(), &result)?;
    Ok(result)
}

/// Puts the key on a server (`host` = alias or hostname).
pub fn install_key(env: &Env, id: &str, host: &str, next: bool) -> CmdResult<keyinstall::InstallResult> {
    let config = store::load(env)?;
    let profile = with_key(&config, id, next)?;
    Ok(keyinstall::install_detached(env, &profile, host_of(&profile, Some(host))?)?)
}

/// Returns the key's new path.
pub fn restore_profile(env: &Env, id: &str) -> CmdResult<String> {
    let _write = writing(env)?;
    let mut config = store::load(env)?;
    let path = archive::restore(env, &mut config, id)?;
    apply::apply_config(env, &config)?;
    Ok(path)
}

/// An archived key generates nothing, so no config changes.
pub fn delete_profile(env: &Env, id: &str) -> CmdResult<()> {
    let _write = writing(env)?;
    let mut config = store::load(env)?;
    Ok(archive::delete(env, &mut config, id)?)
}

pub fn import_proposals(env: &Env) -> CmdResult<Vec<ImportProposal>> {
    Ok(import::proposals_for(env)?)
}

pub fn import_skipped(env: &Env) -> CmdResult<Vec<SkippedBlock>> {
    Ok(import::skipped_for(env)?)
}

#[derive(Debug, Clone, Serialize, Deserialize, Type)]
pub struct ImportDone {
    pub ids: Vec<String>,
    /// Everything written, including the backup of `~/.ssh/config`.
    pub report: ApplyReport,
}

/// Takes over the chosen proposals in one go: saves them as keys, writes
/// the configs and (with `remove_old`) removes the old blocks from
/// `~/.ssh/config`, which gets a backup first.
pub fn import_profiles(env: &Env, chosen: &[ImportProposal], remove_old: bool) -> CmdResult<ImportDone> {
    let _write = writing(env)?;
    let ids = import::import(env, chosen)?;
    let mut report = apply::apply_config(env, &store::load(env)?)?;
    if remove_old {
        let cleanup = apply::apply(env, &import::plan_cleanup(env)?)?;
        report.written.extend(cleanup.written);
        report.backups.extend(cleanup.backups);
    }
    Ok(ImportDone { ids, report })
}

/// Removing the blocks from `~/.ssh/config` that profiles now cover.
/// The entries of an export file, compared with this computer.
pub fn transfer_preview(env: &Env, path: &str) -> CmdResult<Vec<TransferItem>> {
    Ok(transfer::preview(env, &env.expand(path))?)
}

pub fn export_settings(env: &Env, path: &str) -> CmdResult<()> {
    Ok(transfer::export_to(env, &env.expand(path))?)
}

/// Imports the entries `ids` of an export file and writes the configs.
pub fn transfer_import(env: &Env, path: &str, ids: &[String]) -> CmdResult<Transferred> {
    let _write = writing(env)?;
    let done = transfer::import(env, &env.expand(path), ids)?;
    apply::apply_config(env, &store::load(env)?)?;
    Ok(done)
}

pub fn cleanup_preview(env: &Env) -> CmdResult<Plan> {
    Ok(import::plan_cleanup(env)?)
}

pub fn cleanup_apply(env: &Env, expected_diffs: &[String]) -> CmdResult<ApplyReport> {
    let _write = writing(env)?;
    let plan = import::plan_cleanup(env)?;
    let current: Vec<&str> = plan.changes.iter().map(|c| c.diff.as_str()).collect();
    if current != expected_diffs.iter().map(String::as_str).collect::<Vec<_>>() {
        return Err(CmdError { kind: "stale_plan".into(), message: msg!("error_stalePreview") });
    }
    Ok(apply::apply(env, &plan)?)
}

pub fn uninstall_preview(env: &Env, opts: UninstallOptions) -> CmdResult<UninstallPreview> {
    Ok(uninstall::preview(env, opts)?)
}

/// Uninstalls, but only if the plan still matches the previewed diffs.
pub fn uninstall_apply(env: &Env, opts: UninstallOptions, expected_diffs: &[String]) -> CmdResult<ApplyReport> {
    let _write = writing(env)?;
    let plan = uninstall::preview(env, opts)?.plan;
    let current: Vec<&str> = plan.changes.iter().map(|c| c.diff.as_str()).collect();
    if current != expected_diffs.iter().map(String::as_str).collect::<Vec<_>>() {
        return Err(CmdError { kind: "stale_plan".into(), message: msg!("error_stalePreview") });
    }
    Ok(uninstall::uninstall(env, &plan)?)
}

/// A file (or the part of a file) Keybund generates for a profile.
#[derive(Debug, Clone, Serialize, Deserialize, Type)]
pub struct GeneratedFile {
    pub path: String,
    pub content: String,
    /// `true` if `content` is only this profile's part of a shared file.
    pub excerpt: bool,
}

pub fn generated_config(env: &Env, id: &str) -> CmdResult<Vec<GeneratedFile>> {
    let config = store::load(env)?;
    let p = config.profile(id)?;
    let mut files = vec![GeneratedFile {
        path: env.contract(&env.profile_gitconfig(id)),
        content: keybund_core::render::profile_gitconfig(p, env),
        excerpt: false,
    }];
    if !p.folders.is_empty() {
        files.push(GeneratedFile {
            path: env.contract(&env.index_gitconfig()),
            content: keybund_core::render::include_if_blocks(p, env),
            excerpt: true,
        });
    }
    let ssh = keybund_core::render::ssh_host_blocks(&config.settings, p, env.platform);
    if !ssh.is_empty() {
        files.push(GeneratedFile { path: env.contract(&env.ssh_keybund_conf()), content: ssh, excerpt: true });
    }
    Ok(files)
}

#[derive(Debug, Clone, Serialize, Deserialize, Type)]
pub struct Paths {
    pub profiles_file: String,
    pub ssh_config: String,
    pub ssh_keybund_conf: String,
    pub gitconfig: String,
    pub index_gitconfig: String,
    /// The system: the app hides what only exists on Linux (Dolphin's libssh).
    pub platform: keybund_core::env::Platform,
}

pub fn paths(env: &Env) -> Paths {
    Paths {
        profiles_file: env.contract(&env.profiles_file()),
        ssh_config: env.contract(&env.ssh_config()),
        ssh_keybund_conf: env.contract(&env.ssh_keybund_conf()),
        gitconfig: env.contract(&env.gitconfig()),
        index_gitconfig: env.contract(&env.index_gitconfig()),
        platform: env.platform,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use keybund_core::model::{GitIdentity, HostEntry};

    fn env() -> (tempfile::TempDir, Env) {
        let dir = tempfile::tempdir().unwrap();
        let env = Env::with_home(dir.path().canonicalize().unwrap());
        (dir, env)
    }

    fn project(id: &str) -> NewProject {
        NewProject {
            profile: Profile {
                id: id.into(),
                name: format!("Kunde {id}"),
                color: Some("blue".into()),
                key: KeyRef { path: keygen::default_key_path(id), comment: None },
                git: Some(GitIdentity { name: "T".into(), email: format!("t@{id}.de"), sign: false }),
                folders: vec![format!("~/dev/{id}")],
                archived: false,
                next_key: None,
                hosts: vec![HostEntry {
                    hostname: "github.com".into(),
                    provider: Provider::Github,
                    ..Default::default()
                }],
            },
            key: KeyChoice::Generate { comment: format!("t@{id}"), passphrase: None },
            make_default: false,
        }
    }

    #[test]
    fn host_keys_of_git_hosts_are_pinned() {
        let (_d, env) = env();
        create_project(&env, &project("c")).unwrap();
        assert_eq!(host_key_check(&env, "c", None).unwrap(), HostKeyCheck::Pinned);
        assert_eq!(host_key_check(&env, "c", Some("github.com")).unwrap(), HostKeyCheck::Known);
        assert!(host_key_check(&env, "c", Some("nope")).unwrap_err().message.to_string().contains("keinen Host nope"));
    }

    #[test]
    fn settings_change_the_defaults() {
        let (_d, env) = env();
        let mut s = settings(&env).unwrap();
        assert_eq!(s.projects_dir, "~/dev");
        s.projects_dir = format!("{}/work/", env.home.display());
        s.keys_dir = "~/.ssh/k/".into();
        let saved = update_settings(&env, s.clone()).unwrap();
        assert_eq!((saved.projects_dir.as_str(), saved.keys_dir.as_str()), ("~/work", "~/.ssh/k"));
        let d = profile_defaults(&env, "Kunde C", "t", "h").unwrap();
        assert_eq!((d.folder.as_str(), d.key_path.as_str()), ("~/work/kunde-c/", "~/.ssh/k/kunde-c_ed25519"));
        s.keys_dir = "relativ".into();
        assert_eq!(update_settings(&env, s).unwrap_err().kind, "invalid_path");
    }

    #[test]
    fn defaults_from_name() {
        let (_d, env) = env();
        let d = profile_defaults(&env, "Kunde C", "tristan", "zentrale").unwrap();
        assert_eq!(d.id, "kunde-c");
        assert_eq!(d.key_path, "~/.ssh/kunde-c_ed25519");
        assert_eq!(d.folder, "~/dev/kunde-c/");
        assert_eq!(d.key_comment, "tristan@zentrale-kunde-c");
        assert!(!d.key_exists && !d.id_taken);
    }

    #[test]
    fn preview_writes_nothing_and_create_writes_everything() {
        let (_d, env) = env();
        let p = project("c");
        let plan = preview_new_project(&env, &p).unwrap();
        assert!(plan.changes.iter().any(|c| c.path == "~/.config/keybund/git/c.gitconfig"));
        assert!(plan.changes.iter().any(|c| c.diff.contains("+[includeIf \"gitdir:~/dev/c/\"]")));
        assert!(!env.profiles_file().exists());
        assert!(!env.home.join("dev/c").exists());

        let created = create_project(&env, &p).unwrap();
        assert!(created.public_key.starts_with("ssh-ed25519 "));
        assert!(!created.profile.is_default, "the standard key is only set on request");
        assert_eq!(created.profile.add_key_urls[0].url, "https://github.com/settings/ssh/new");
        assert!(env.home.join("dev/c").is_dir());
        assert!(plan_changes(&env).unwrap().is_empty());

        let view = load_profiles(&env).unwrap();
        assert_eq!(view.profiles.len(), 1);
        assert_eq!(view.pending_changes, 0);
        assert!(view.profiles[0].key.fingerprint.as_deref().unwrap().starts_with("SHA256:"));

        assert_eq!(create_project(&env, &p).unwrap_err().kind, "duplicate_id");
    }

    #[test]
    fn changes_are_applied_right_away() {
        let (_d, env) = env();
        create_project(&env, &project("a")).unwrap();
        let mut view = load_profiles(&env).unwrap().profiles.remove(0);
        view.profile.git.as_mut().unwrap().sign = true;
        update_profile(&env, view.profile).unwrap();
        assert!(std::fs::read_to_string(env.profile_gitconfig("a")).unwrap().contains("gpgsign = true"));
        assert!(plan_changes(&env).unwrap().is_empty());

        let mut s = settings(&env).unwrap();
        s.known_hosts_per_profile = !s.known_hosts_per_profile;
        update_settings(&env, s).unwrap();
        set_default_profile(&env, None).unwrap();
        assert!(!std::fs::read_to_string(env.index_gitconfig()).unwrap().contains("sshCommand"));
        assert_eq!(load_profiles(&env).unwrap().pending_changes, 0);
    }

    #[test]
    fn files_changed_outside_are_restored_with_stale_check() {
        let (_d, env) = env();
        create_project(&env, &project("a")).unwrap();
        std::fs::write(env.profile_gitconfig("a"), "kaputt\n").unwrap();

        let plan = plan_changes(&env).unwrap();
        assert!(!plan.is_empty());
        let diffs: Vec<String> = plan.changes.iter().map(|c| c.diff.clone()).collect();
        assert_eq!(apply_changes(&env, &[]).unwrap_err().kind, "stale_plan");
        apply_changes(&env, &diffs).unwrap();
        assert!(std::fs::read_to_string(env.profile_gitconfig("a")).unwrap().contains("sshCommand"));
    }

    #[test]
    fn clone_preview_matches_by_host() {
        let (_d, env) = env();
        create_project(&env, &project("a")).unwrap();
        create_project(&env, &project("b")).unwrap();
        let preview = clone_preview(&env, "git@github.com:team/portal.git").unwrap();
        assert!(preview.matched);
        assert_eq!(preview.candidates.len(), 2);
        assert_eq!(preview.candidates[0].target.as_deref(), Some("~/dev/a/portal"));
        let preview = clone_preview(&env, "git@gitlab.example.org:x/y.git").unwrap();
        assert!(!preview.matched);
        assert_eq!(clone_preview(&env, "nonsense").unwrap_err().kind, "invalid_url");
    }

    #[test]
    fn archive_then_plan_removes_configs() {
        let (_d, env) = env();
        create_project(&env, &project("a")).unwrap();
        create_project(&env, &project("b")).unwrap();
        let res = archive_profile(&env, "b").unwrap();
        assert_eq!(res.key_path, "~/.ssh/archive/b_ed25519");
        assert!(!env.profile_gitconfig("b").exists());
        assert!(plan_changes(&env).unwrap().is_empty());
        set_default_profile(&env, Some("a".into())).unwrap();
        assert_eq!(load_profiles(&env).unwrap().default_profile.as_deref(), Some("a"));
    }

    #[test]
    fn generated_config_for_profile() {
        let (_d, env) = env();
        create_project(&env, &project("a")).unwrap();
        let files = generated_config(&env, "a").unwrap();
        assert_eq!(files[0].path, "~/.config/keybund/git/a.gitconfig");
        assert!(files[0].content.contains("sshCommand = ssh -i ~/.ssh/a_ed25519 -o IdentitiesOnly=yes"));
        assert!(files[1].excerpt && files[1].content.contains("gitdir:~/dev/a/"));
        assert_eq!(files.len(), 2, "no ssh block without alias");
    }

    #[test]
    fn import_then_cleanup() {
        let (_d, env) = env();
        std::fs::create_dir_all(env.ssh_dir()).unwrap();
        keygen::generate(
            &env,
            &GenerateOptions { path: "~/.ssh/privat_ed25519".into(), comment: "x".into(), passphrase: None },
        )
        .unwrap();
        std::fs::write(env.ssh_config(), "# Privat\nHost github.com\n  IdentityFile ~/.ssh/privat_ed25519\n").unwrap();
        assert_eq!(load_profiles(&env).unwrap().import_available, 1);

        let proposals = import_proposals(&env).unwrap();
        assert_eq!(import_profiles(&env, &proposals, false).unwrap().ids, ["privat"]);
        let view = load_profiles(&env).unwrap();
        assert_eq!(view.import_available, 0);
        assert_eq!(view.default_profile.as_deref(), Some("privat"));
        assert_eq!(view.pending_changes, 0);

        let cleanup = cleanup_preview(&env).unwrap();
        assert_eq!(cleanup.changes.len(), 1);
        assert_eq!(cleanup_apply(&env, &[]).unwrap_err().kind, "stale_plan");
        let diffs: Vec<String> = cleanup.changes.iter().map(|c| c.diff.clone()).collect();
        cleanup_apply(&env, &diffs).unwrap();
        assert_eq!(std::fs::read_to_string(env.ssh_config()).unwrap(), "Include ~/.ssh/config.d/keybund.conf\n");
        assert!(cleanup_preview(&env).unwrap().is_empty());
    }

    #[test]
    fn import_in_one_step() {
        let (_d, env) = env();
        std::fs::create_dir_all(env.ssh_dir()).unwrap();
        keygen::generate(
            &env,
            &GenerateOptions { path: "~/.ssh/kunde_ed25519".into(), comment: "x".into(), passphrase: None },
        )
        .unwrap();
        std::fs::write(
            env.ssh_config(),
            "Host kunde\n  HostName gitlab.kunde.de\n  IdentityFile ~/.ssh/kunde_ed25519\n",
        )
        .unwrap();
        let done = import_profiles(&env, &import_proposals(&env).unwrap(), true).unwrap();
        assert_eq!(done.ids, ["kunde"]);
        assert!(done.report.written.contains(&"~/.ssh/config".to_string()));
        assert_eq!(done.report.backups.len(), 1, "{:?}", done.report);
        assert!(std::fs::read_to_string(env.ssh_keybund_conf()).unwrap().contains("Host kunde"));
        assert_eq!(std::fs::read_to_string(env.ssh_config()).unwrap(), "Include ~/.ssh/config.d/keybund.conf\n");
        let view = load_profiles(&env).unwrap();
        assert_eq!((view.pending_changes, view.import_available), (0, 0));
        assert!(cleanup_preview(&env).unwrap().is_empty());
    }

    #[test]
    fn add_a_server_to_an_existing_profile() {
        let (_d, env) = env();
        create_project(&env, &project("privat")).unwrap();
        let nas = HostEntry {
            alias: Some(" nas ".into()),
            hostname: "192.168.1.5".into(),
            user: Some("".into()),
            ..Default::default()
        };
        let plan = preview_add_host(&env, "privat", nas.clone()).unwrap();
        assert!(plan.changes.iter().any(|c| c.diff.contains("+Host nas 192.168.1.5")));
        let view = add_host(&env, "privat", nas.clone()).unwrap();
        assert_eq!(view.profile.hosts[1].alias.as_deref(), Some("nas"));
        assert_eq!(view.profile.hosts[1].user, None);
        assert!(std::fs::read_to_string(env.ssh_keybund_conf()).unwrap().contains("Host nas 192.168.1.5"));
        assert!(plan_changes(&env).unwrap().is_empty());
        // The same server cannot go to a second profile.
        create_project(&env, &project("other")).unwrap();
        assert_eq!(add_host(&env, "other", nas).unwrap_err().kind, "duplicate_alias");
    }

    #[test]
    fn an_edited_server_replaces_the_old_one_and_its_test() {
        let (_d, env) = env();
        create_project(&env, &project("privat")).unwrap();
        let nas = HostEntry { alias: Some("nas".into()), hostname: "192.168.1.5".into(), ..Default::default() };
        let mut profile = add_host(&env, "privat", nas).unwrap().profile;
        let test = r#"{"privat/nas": {"host": "nas", "success": true, "account": null, "message": "ok", "at": 1.0}}"#;
        std::fs::write(env.last_tests_file(), test).unwrap();
        // Something else changes: the result stays.
        profile.name = "Zuhause".into();
        assert_eq!(update_profile(&env, profile.clone()).unwrap().host_tests.len(), 1);
        profile.hosts[1].hostname = "192.168.1.6".into();
        assert!(update_profile(&env, profile).unwrap().host_tests.is_empty());
        let conf = std::fs::read_to_string(env.ssh_keybund_conf()).unwrap();
        assert!(conf.contains("Host nas 192.168.1.6") && !conf.contains("192.168.1.5"));
    }

    #[test]
    fn only_servers_of_active_keys_can_be_opened() {
        let (_d, env) = env();
        create_project(&env, &project("privat")).unwrap();
        let nas = HostEntry { alias: Some("nas".into()), hostname: "192.168.1.5".into(), ..Default::default() };
        let git = add_host(&env, "privat", nas).unwrap().profile.hosts[0].hostname.clone();
        assert_eq!(server_name(&env, "privat", "nas").unwrap(), "nas");
        // By address too; ssh gets the name with the Host block.
        assert_eq!(server_name(&env, "privat", "192.168.1.5").unwrap(), "nas");
        assert_eq!(server_name(&env, "privat", &git).unwrap_err().kind, "no_host");
        assert_eq!(server_name(&env, "privat", "other").unwrap_err().kind, "no_host");
        archive_profile(&env, "privat").unwrap();
        assert_eq!(server_name(&env, "privat", "nas").unwrap_err().kind, "archived");
    }

    #[test]
    fn settings_move_to_another_computer() {
        let (_a, old) = env();
        create_project(&old, &project("privat")).unwrap();
        let file = old.home.join("export.toml").display().to_string();
        export_settings(&old, &file).unwrap();
        let (_b, new) = env();
        let items = transfer_preview(&new, &file).unwrap();
        assert!(!items[0].key_exists);
        let done = transfer_import(&new, &file, &["privat".into()]).unwrap();
        assert_eq!(done.missing_keys, ["~/.ssh/privat_ed25519"]);
        // The configs are written, although the key is still to be copied.
        assert!(plan_changes(&new).unwrap().is_empty());
        assert_eq!(load_profiles(&new).unwrap().profiles[0].profile, load_profiles(&old).unwrap().profiles[0].profile);
        assert_eq!(transfer_preview(&new, "~/nope.toml").unwrap_err().kind, "io");
    }

    #[test]
    fn uninstall_with_preview() {
        let (_d, env) = env();
        create_project(&env, &project("a")).unwrap();
        let opts = UninstallOptions::default();
        let preview = uninstall_preview(&env, opts).unwrap();
        assert!(preview.plan.changes.iter().any(|c| c.path == "~/.ssh/config.d/keybund.conf"));
        assert_eq!(uninstall_apply(&env, opts, &[]).unwrap_err().kind, "stale_plan");
        let diffs: Vec<String> = preview.plan.changes.iter().map(|c| c.diff.clone()).collect();
        uninstall_apply(&env, opts, &diffs).unwrap();
        assert!(!env.ssh_keybund_conf().exists());
        assert_eq!(load_profiles(&env).unwrap().profiles.len(), 1);
    }

    #[test]
    fn existing_key_is_used_as_is() {
        let (_d, env) = env();
        std::fs::create_dir_all(env.ssh_dir()).unwrap();
        keygen::generate(
            &env,
            &GenerateOptions { path: "~/.ssh/id_ed25519".into(), comment: "x".into(), passphrase: None },
        )
        .unwrap();
        let mut p = project("srv");
        p.key = KeyChoice::Existing { path: "~/.ssh/id_ed25519".into() };
        let created = create_project(&env, &p).unwrap();
        assert_eq!(created.profile.profile.key.path, "~/.ssh/id_ed25519");
        assert!(!env.home.join(".ssh/srv_ed25519").exists());
        assert_eq!(scan_keys(&env).unwrap()[0].used_by.as_deref(), Some("srv"));
    }
}
