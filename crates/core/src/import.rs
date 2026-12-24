//! Taking over an existing `~/.ssh/config`: every `Host` block with an
//! `IdentityFile` becomes a proposal for a profile that uses the existing
//! key (nothing is moved). After the import, the migrated blocks can be
//! removed from `~/.ssh/config`, so they no longer mix their key into the
//! profiles' connections.

use std::collections::BTreeMap;
use std::path::Path;

use serde::{Deserialize, Serialize};

use crate::apply::{self, Plan};
use crate::i18n::Msg;
use crate::model::{Config, HostEntry, KeyRef, Profile, Provider};
use crate::msg;
use crate::{fsutil, store, Env, Error, Result};

/// One `Host` block of an ssh config.
#[derive(Debug, Clone, PartialEq)]
pub struct HostBlock {
    /// The single host pattern, e.g. `github.com` or `nebenjob`.
    pub pattern: String,
    pub hostname: Option<String>,
    pub user: Option<String>,
    pub port: Option<u16>,
    pub proxy_jump: Option<String>,
    pub identity_files: Vec<String>,
    /// Directives Keybund does not carry over as written, e.g. `ProxyCommand`, `LocalForward`.
    pub other: Vec<String>,
    /// Comment line directly above the block, e.g. `Privater Account`.
    pub comment: Option<String>,
    /// Lines `[start, end)` of the block including its comment.
    pub start: usize,
    pub end: usize,
}

/// A `Host` or `Match` line and what belongs to it.
struct Section {
    /// `host` or `match`.
    keyword: String,
    /// What follows the keyword: the patterns.
    value: String,
    /// The line of the keyword, and the end (exclusive) without what leads into the next section.
    line: usize,
    end: usize,
}

fn sections(lines: &[&str]) -> Vec<Section> {
    let starts: Vec<(usize, String, String)> = (0..lines.len())
        .filter_map(|i| keyword_value(lines[i]).map(|(k, v)| (i, k, v)))
        .filter(|(_, k, _)| k == "host" || k == "match")
        .collect();
    let next = starts.iter().skip(1).map(|s| s.0).chain([lines.len()]).collect::<Vec<_>>();
    starts
        .into_iter()
        .zip(next)
        .map(|((line, keyword, value), next)| {
            // Blank lines and comments before the next section lead into that one.
            let mut end = next;
            while end > line + 1 && (lines[end - 1].trim().is_empty() || lines[end - 1].trim_start().starts_with('#')) {
                end -= 1;
            }
            Section { keyword, value, line, end }
        })
        .collect()
}

/// The pattern of a `Host` line that names exactly one host.
fn single_host(section: &Section) -> Option<&str> {
    let mut patterns = section.value.split_whitespace();
    let first = patterns.next().filter(|p| !p.contains(['*', '?', '!']))?;
    (section.keyword == "host" && patterns.next().is_none()).then_some(first)
}

/// A section with a key of its own that Keybund cannot take over.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "specta", derive(specta::Type))]
pub struct SkippedBlock {
    /// The line as it stands, e.g. `Host web1 web2`.
    pub title: String,
    /// Its line number, from 1.
    pub line: u32,
    pub reason: Msg,
}

/// Sections with an `IdentityFile` that [`parse_ssh_config`] leaves out, so the import can say so
/// instead of passing over them in silence.
pub fn skipped_blocks(ssh_config: &str) -> Vec<SkippedBlock> {
    let lines: Vec<&str> = ssh_config.lines().collect();
    let has_key = |s: &Section| {
        lines[s.line + 1..s.end].iter().any(|l| keyword_value(l).is_some_and(|(k, _)| k == "identityfile"))
    };
    sections(&lines)
        .iter()
        .filter(|s| single_host(s).is_none() && has_key(s))
        .map(|s| SkippedBlock {
            title: lines[s.line].trim().to_string(),
            line: s.line as u32 + 1,
            reason: if s.keyword == "match" {
                msg!("import_skippedMatch")
            } else if s.value.contains(['*', '?', '!']) {
                msg!("import_skippedPattern")
            } else {
                msg!("import_skippedSeveral")
            },
        })
        .collect()
}

/// [`skipped_blocks`] of the current `~/.ssh/config`.
pub fn skipped_for(env: &Env) -> Result<Vec<SkippedBlock>> {
    Ok(skipped_blocks(&fsutil::read_optional(&env.ssh_config())?.unwrap_or_default()))
}

fn keyword_value(line: &str) -> Option<(String, String)> {
    let t = line.trim();
    if t.is_empty() || t.starts_with('#') {
        return None;
    }
    let (k, v) = match t.find(|c: char| c.is_whitespace() || c == '=') {
        Some(i) => (&t[..i], t[i..].trim_start_matches(|c: char| c.is_whitespace() || c == '=')),
        None => (t, ""),
    };
    Some((k.to_ascii_lowercase(), v.trim().trim_matches('"').to_string()))
}

/// Parses the `Host` blocks with exactly one plain pattern (no wildcards,
/// no negation). `Match` blocks and global options are ignored.
pub fn parse_ssh_config(text: &str) -> Vec<HostBlock> {
    let lines: Vec<&str> = text.lines().collect();
    let mut blocks = Vec::new();
    for section in sections(&lines) {
        let Some(pattern) = single_host(&section) else { continue };
        let (i, end) = (section.line, section.end);
        // One comment line directly above the Host line belongs to the block.
        // A longer comment is the file's header ("managed by chezmoi", "do not
        // edit"), not the block's name, and stays where it is.
        let is_comment = |n: usize| lines[n].trim_start().starts_with('#');
        let mut start = i;
        if i >= 1 && is_comment(i - 1) && (i == 1 || !is_comment(i - 2)) {
            start = i - 1;
        }
        let comment = (start < i)
            .then(|| lines[i - 1].trim_start().trim_start_matches('#').trim().to_string())
            .filter(|c| !c.is_empty());
        let mut block = HostBlock {
            pattern: pattern.to_string(),
            hostname: None,
            user: None,
            port: None,
            proxy_jump: None,
            identity_files: Vec::new(),
            other: Vec::new(),
            comment,
            start,
            end,
        };
        for line in &lines[i + 1..end] {
            match keyword_value(line) {
                Some((k, v)) if k == "hostname" => block.hostname = Some(v),
                Some((k, v)) if k == "user" => block.user = Some(v),
                Some((k, v)) if k == "port" => block.port = v.parse().ok(),
                Some((k, v)) if k == "identityfile" => block.identity_files.push(v),
                Some((k, v)) if k == "proxyjump" && store::is_valid_jump(&v) => block.proxy_jump = Some(v),
                // Implied by Keybund's own Host block.
                Some((k, _)) if k == "identitiesonly" || k == "addkeystoagent" => {}
                Some(_) => {
                    let name = line.trim().split(|c: char| c.is_whitespace() || c == '=').next();
                    block.other.extend(name.map(str::to_string));
                }
                None => {}
            }
        }
        blocks.push(block);
    }
    blocks
}

/// A profile Keybund proposes to create from existing ssh config.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[cfg_attr(feature = "specta", derive(specta::Type))]
pub struct ImportProposal {
    /// Prefilled profile; name, id, color and folders can be changed.
    pub profile: Profile,
    /// Use as default profile (the key for the host outside of all folders).
    pub make_default: bool,
    /// The `Host` patterns this proposal replaces.
    pub blocks: Vec<String>,
    pub key_exists: bool,
    /// Hints for the user, e.g. that a folder is needed.
    pub notes: Vec<Msg>,
}

/// A git host several keys may use: the public ones, or one another key has.
fn shared_host(config: &Config, hostname: &str) -> bool {
    ["github.com", "gitlab.com", "bitbucket.org"].iter().any(|h| h.eq_ignore_ascii_case(hostname))
        || config.profiles.iter().any(|p| p.hosts.iter().any(|h| h.hostname.eq_ignore_ascii_case(hostname)))
}

/// Turns a key path into a profile id: `~/.ssh/privat_ed25519` → `privat`.
fn id_from_key(path: &str) -> Option<String> {
    let stem = Path::new(path).file_name()?.to_string_lossy().into_owned();
    let stem = ["_ed25519", "_ecdsa", "_rsa", "_ed25519_sk"]
        .iter()
        .fold(stem, |s, suffix| s.trim_end_matches(suffix).to_string());
    if stem.starts_with("id_") || stem == "id" {
        return None;
    }
    Some(store::slugify(&stem)).filter(|s| !s.is_empty())
}

/// Proposals for all blocks of `ssh_config` that are not yet covered by a
/// profile, one per key.
pub fn proposals(env: &Env, config: &Config, ssh_config: &str) -> Vec<ImportProposal> {
    let blocks = parse_ssh_config(ssh_config);
    let mut by_key: BTreeMap<String, Vec<&HostBlock>> = BTreeMap::new();
    let mut order: Vec<String> = Vec::new();
    for b in &blocks {
        let Some(identity) = b.identity_files.first() else { continue };
        let key = env.contract(&env.expand(identity));
        let covered = config.profiles.iter().any(|p| {
            env.expand(&p.key.path) == env.expand(&key)
                && p.hosts.iter().any(|h| {
                    h.target_name().eq_ignore_ascii_case(&b.pattern) || h.hostname.eq_ignore_ascii_case(&b.pattern)
                })
        });
        if covered {
            continue;
        }
        if !by_key.contains_key(&key) {
            order.push(key.clone());
        }
        by_key.entry(key).or_default().push(b);
    }

    let mut taken: Vec<String> = config.profiles.iter().map(|p| p.id.clone()).collect();
    let mut default_given = config.default_profile.is_some();
    let mut out = Vec::new();
    for key in order {
        let blocks = &by_key[&key];
        let first = blocks[0];
        let name = first.comment.clone().unwrap_or_else(|| first.pattern.clone());
        let base = id_from_key(&key).unwrap_or_else(|| store::slugify(&first.pattern));
        let mut id = base.clone();
        let mut n = 2;
        while taken.contains(&id) {
            id = format!("{base}-{n}");
            n += 1;
        }
        taken.push(id.clone());

        let mut notes = Vec::new();
        let mut make_default = false;
        let mut needs_folder = false;
        let hosts: Vec<HostEntry> = blocks
            .iter()
            .map(|b| {
                let hostname = b.hostname.clone().unwrap_or_else(|| b.pattern.clone());
                let provider = Provider::detect(&hostname);
                let same_name = hostname.eq_ignore_ascii_case(&b.pattern);
                // A plain `Host github.com` becomes the default profile for that
                // host (keys via core.sshCommand, no Host block, so it cannot mix
                // with other profiles on the same host). Only one can be default.
                let alias = if same_name && provider.is_git_host() && !default_given {
                    default_given = true;
                    make_default = true;
                    None
                } else if same_name && (!provider.is_git_host() || shared_host(config, &hostname)) {
                    // A server without alias: Keybund's block matches its hostname anyway.
                    // A plain github.com while another key is default: never a
                    // `Host github.com` block – it would add this key to every
                    // connection to github.com, also those of other keys.
                    if provider.is_git_host() {
                        needs_folder = true;
                    }
                    None
                } else {
                    Some(b.pattern.clone())
                };
                let user = b.user.clone().filter(|u| !(provider.is_git_host() && u == "git"));
                HostEntry {
                    alias,
                    hostname,
                    user,
                    port: b.port.filter(|p| *p != 22),
                    proxy_jump: b.proxy_jump.clone(),
                    provider,
                }
            })
            .collect();
        if needs_folder {
            notes.push(msg!("import_needsFolder"));
        }
        if make_default {
            let host = hosts.iter().find(|h| h.alias.is_none()).map(|h| h.hostname.as_str()).unwrap_or_default();
            notes.push(msg!("import_becomesDefault", host = host));
        }
        if blocks.iter().any(|b| b.identity_files.len() > 1) {
            notes.push(msg!("import_severalIdentityFiles"));
        }
        for b in blocks.iter().filter(|b| !b.other.is_empty()) {
            let mut options = b.other.clone();
            options.dedup();
            notes.push(msg!("import_keepsBlock", host = &b.pattern, options = options.join(", ")));
        }
        let key_exists = env.expand(&key).exists();
        if !key_exists {
            notes.push(msg!("import_keyFileMissing", path = &key));
        }
        out.push(ImportProposal {
            profile: Profile {
                id,
                name,
                color: None,
                key: KeyRef { path: key.clone(), comment: None },
                git: None,
                folders: Vec::new(),
                archived: false,
                next_key: None,
                hosts,
            },
            make_default,
            blocks: blocks.iter().map(|b| b.pattern.clone()).collect(),
            key_exists,
            notes,
        });
    }
    out
}

/// Proposals for the current `~/.ssh/config`.
pub fn proposals_for(env: &Env) -> Result<Vec<ImportProposal>> {
    let config = store::load(env)?;
    let ssh = fsutil::read_optional(&env.ssh_config())?.unwrap_or_default();
    Ok(proposals(env, &config, &ssh))
}

/// Saves the chosen proposals as profiles. Configs are written by the next apply.
pub fn import(env: &Env, chosen: &[ImportProposal]) -> Result<Vec<String>> {
    let mut config = store::load(env)?;
    let mut ids = Vec::new();
    for proposal in chosen {
        let mut profile = proposal.profile.clone();
        profile.folders =
            profile.folders.iter().filter(|f| !f.trim().is_empty()).map(|f| store::normalize_folder(env, f)).collect();
        if config.profiles.iter().any(|p| p.id == profile.id) {
            return Err(Error::DuplicateId(profile.id));
        }
        if proposal.make_default {
            config.default_profile = Some(profile.id.clone());
        }
        ids.push(profile.id.clone());
        config.profiles.push(profile);
    }
    store::save(env, &config)?;
    Ok(ids)
}

/// Blocks of `ssh_config` that a profile now covers with the same key.
/// Blocks with more than Keybund writes (forwards, a second
/// IdentityFile …) stay: removing them would lose those settings, and their
/// key is the profile's own anyway. So does a block with a ProxyJump the host
/// does not have: it was imported before Keybund knew that option.
pub fn migrated_blocks<'a>(env: &Env, config: &Config, blocks: &'a [HostBlock]) -> Vec<&'a HostBlock> {
    blocks
        .iter()
        .filter(|b| b.other.is_empty() && b.identity_files.len() == 1)
        .filter(|b| {
            let Some(identity) = b.identity_files.first() else { return false };
            config.active_profiles().any(|p| {
                env.expand(&p.key.path) == env.expand(identity)
                    && p.hosts.iter().filter(|h| b.proxy_jump.is_none() || h.proxy_jump.is_some()).any(|h| {
                        h.ssh_patterns().iter().any(|s| s.eq_ignore_ascii_case(&b.pattern))
                            || (h.alias.is_none() && h.hostname.eq_ignore_ascii_case(&b.pattern))
                    })
            })
        })
        .collect()
}

/// `ssh_config` without the given blocks (and the blank line after each).
pub fn without_blocks(ssh_config: &str, remove: &[&HostBlock]) -> String {
    let lines: Vec<&str> = ssh_config.lines().collect();
    let mut drop = vec![false; lines.len()];
    for b in remove {
        let mut end = b.end;
        if end < lines.len() && lines[end].trim().is_empty() {
            end += 1;
        }
        for d in drop.iter_mut().take(end).skip(b.start) {
            *d = true;
        }
    }
    let nl = crate::apply::newline(ssh_config);
    let kept: Vec<&str> = lines.iter().zip(&drop).filter(|(_, d)| !**d).map(|(l, _)| *l).collect();
    let mut out = kept.join(nl);
    while out.ends_with(&format!("{nl}{nl}")) {
        out.truncate(out.len() - nl.len());
    }
    if !out.is_empty() && !out.ends_with(nl) {
        out.push_str(nl);
    }
    out
}

/// The change to `~/.ssh/config` that removes all migrated blocks.
pub fn plan_cleanup(env: &Env) -> Result<Plan> {
    let config = store::load(env)?;
    let current = fsutil::read_optional(&env.ssh_config())?.unwrap_or_default();
    let blocks = parse_ssh_config(&current);
    let migrated = migrated_blocks(env, &config, &blocks);
    if migrated.is_empty() {
        return Ok(Plan::default());
    }
    apply::plan_user_file(env, &env.ssh_config(), without_blocks(&current, &migrated))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn keeps_blocks_with_settings_keybund_does_not_write() {
        let env = Env::with_home("/home/t");
        let text = "Host srv\n  HostName 1.2.3.4\n  IdentityFile ~/.ssh/k\n  ProxyJump bastion\n  LocalForward 8080 localhost:80\n\nHost plain\n  HostName 5.6.7.8\n  IdentityFile ~/.ssh/k\n  IdentitiesOnly yes\n";
        let blocks = parse_ssh_config(text);
        assert_eq!(blocks[0].other, ["LocalForward"]);
        assert_eq!(blocks[0].proxy_jump.as_deref(), Some("bastion"));
        assert!(blocks[1].other.is_empty());
        let mut config = Config::default();
        config.profiles.push(Profile {
            id: "k".into(),
            name: "K".into(),
            key: KeyRef { path: "~/.ssh/k".into(), comment: None },
            hosts: vec![
                HostEntry { alias: Some("srv".into()), hostname: "1.2.3.4".into(), ..Default::default() },
                HostEntry { alias: Some("plain".into()), hostname: "5.6.7.8".into(), ..Default::default() },
            ],
            ..Default::default()
        });
        let migrated = migrated_blocks(&env, &config, &blocks);
        assert_eq!(migrated.iter().map(|b| b.pattern.as_str()).collect::<Vec<_>>(), ["plain"]);
        assert!(without_blocks(text, &migrated).contains("LocalForward 8080"));
    }

    /// Taken over before Keybund knew ProxyJump: the entry has none, only the old block does.
    #[test]
    fn keeps_a_block_whose_jump_host_the_entry_does_not_have() {
        let env = Env::with_home("/home/t");
        let text = "Host nas\n  HostName 10.0.0.5\n  IdentityFile ~/.ssh/k\n  ProxyJump bastion\n";
        let blocks = parse_ssh_config(text);
        let mut host = HostEntry { alias: Some("nas".into()), hostname: "10.0.0.5".into(), ..Default::default() };
        let config = |host: &HostEntry| Config {
            profiles: vec![Profile {
                id: "k".into(),
                key: KeyRef { path: "~/.ssh/k".into(), comment: None },
                hosts: vec![host.clone()],
                ..Default::default()
            }],
            ..Default::default()
        };
        assert!(migrated_blocks(&env, &config(&host), &blocks).is_empty(), "the way to the server would be lost");
        host.proxy_jump = Some("bastion".into());
        assert_eq!(migrated_blocks(&env, &config(&host), &blocks).len(), 1);
    }

    #[test]
    fn says_what_the_import_leaves_out() {
        let text = "Host web1 web2\n  IdentityFile ~/.ssh/web\n\nHost *.lan\n  IdentityFile ~/.ssh/lan\n\nHost *\n  ServerAliveInterval 60\n\nMatch host foo\n  IdentityFile ~/.ssh/foo\n\nHost ok\n  IdentityFile ~/.ssh/ok\n  LocalForward 1 a:1\n  LocalForward 2 a:2\n";
        let found: Vec<(String, u32, String)> =
            skipped_blocks(text).into_iter().map(|s| (s.title, s.line, s.reason.key)).collect();
        assert_eq!(
            found,
            [
                ("Host web1 web2".to_string(), 1, "import_skippedSeveral".to_string()),
                ("Host *.lan".to_string(), 4, "import_skippedPattern".to_string()),
                ("Match host foo".to_string(), 10, "import_skippedMatch".to_string()),
            ],
            "a block without a key of its own (Host *) concerns no key"
        );
        let notes = &proposals(&Env::with_home("/home/t"), &Config::default(), text)[0].notes;
        let kept = notes.iter().find(|n| n.key == "import_keepsBlock").expect("a note about LocalForward");
        assert!(kept.to_string().contains("LocalForward") && !kept.to_string().contains("LocalForward, LocalForward"));
    }

    /// The ssh config of the issue report.
    const USER_CONFIG: &str = "Include ~/.ssh/config.d/keybund.conf

# Privater Account
Host github.com
    HostName github.com
    User git
    IdentityFile ~/.ssh/privat_ed25519
    IdentitiesOnly yes

# Nebenjob Account
Host nebenjob
    HostName github.com
    User git
    IdentityFile ~/.ssh/nebenjob/id_ed25519
    IdentitiesOnly yes

# Nordlicht-Media
Host gitlab.nordlicht.de
    HostName gitlab.nordlicht.de
    User git
    IdentityFile ~/.ssh/nordlicht-media_ed25519
    IdentitiesOnly yes

Host *.internal !x.internal
    User admin

Match host foo
    IdentityFile ~/.ssh/foo
";

    #[test]
    fn a_file_header_is_not_a_block_comment() {
        // A longer comment above the first block is the file's header: it is
        // neither the block's name nor removed with the block.
        let text = "# ~/.ssh/config – managed by chezmoi\n# DO NOT EDIT by hand\nHost github.com\n    IdentityFile ~/.ssh/a\n\nHost b\n    User x\n";
        let blocks = parse_ssh_config(text);
        assert_eq!(blocks[0].comment, None);
        assert_eq!(blocks[0].start, 2);
        assert_eq!(
            without_blocks(text, &[&blocks[0]]),
            "# ~/.ssh/config – managed by chezmoi\n# DO NOT EDIT by hand\nHost b\n    User x\n"
        );
        // One comment line directly above is the block's name, also at the top of the file.
        let blocks = parse_ssh_config("# Work\nHost work\n    User x\n");
        assert_eq!(blocks[0].comment.as_deref(), Some("Work"));
        let blocks = parse_ssh_config("Host a\n    User x\n\n# Work\nHost work\n    User y\n");
        assert_eq!(blocks[1].comment.as_deref(), Some("Work"));
        assert_eq!(blocks[1].start, 3);
    }

    #[test]
    fn parses_host_blocks() {
        let blocks = parse_ssh_config(USER_CONFIG);
        let patterns: Vec<&str> = blocks.iter().map(|b| b.pattern.as_str()).collect();
        assert_eq!(patterns, ["github.com", "nebenjob", "gitlab.nordlicht.de"]);
        let gh = &blocks[0];
        assert_eq!(gh.comment.as_deref(), Some("Privater Account"));
        assert_eq!(gh.identity_files, ["~/.ssh/privat_ed25519"]);
        assert_eq!(gh.user.as_deref(), Some("git"));
        let lines: Vec<&str> = USER_CONFIG.lines().collect();
        assert_eq!(lines[gh.start], "# Privater Account");
        assert_eq!(lines[gh.end - 1], "    IdentitiesOnly yes");
        assert_eq!(blocks[1].hostname.as_deref(), Some("github.com"));
    }

    #[test]
    fn proposes_profiles_like_the_user_would() {
        let env = Env::with_home("/home/t");
        let p = proposals(&env, &Config::default(), USER_CONFIG);
        assert_eq!(p.len(), 3);

        let privat = &p[0];
        assert_eq!((privat.profile.id.as_str(), privat.profile.name.as_str()), ("privat", "Privater Account"));
        assert!(privat.make_default);
        assert_eq!(
            privat.profile.hosts,
            [HostEntry { hostname: "github.com".into(), provider: Provider::Github, ..Default::default() }]
        );

        let pflege = &p[1];
        assert_eq!(pflege.profile.id, "nebenjob", "id_ed25519 says nothing, the alias does");
        assert!(!pflege.make_default);
        assert_eq!(pflege.profile.hosts[0].alias.as_deref(), Some("nebenjob"));
        assert_eq!(pflege.profile.hosts[0].hostname, "github.com");
        assert_eq!(pflege.profile.key.path, "~/.ssh/nebenjob/id_ed25519");

        let scomm = &p[2];
        assert_eq!(scomm.profile.id, "nordlicht-media");
        assert_eq!(
            scomm.profile.hosts[0].alias.as_deref(),
            Some("gitlab.nordlicht.de"),
            "a second plain host keeps its Host block"
        );
        assert_eq!(scomm.profile.hosts[0].provider, Provider::Gitlab);
        assert!(scomm.profile.hosts[0].user.is_none());
    }

    #[test]
    fn existing_default_and_imported_blocks_are_respected() {
        let env = Env::with_home("/home/t");
        let mut config = Config::default();
        config.profiles.push(Profile {
            id: "privat".into(),
            name: "Privat".into(),
            key: KeyRef { path: "~/.ssh/privat_ed25519".into(), comment: None },
            hosts: vec![HostEntry { hostname: "github.com".into(), provider: Provider::Github, ..Default::default() }],
            ..Default::default()
        });
        config.default_profile = Some("privat".into());
        let p = proposals(&env, &config, USER_CONFIG);
        assert_eq!(p.iter().map(|x| x.profile.id.as_str()).collect::<Vec<_>>(), ["nebenjob", "nordlicht-media"]);
        assert!(p.iter().all(|x| !x.make_default));

        // The privat block is now covered by a profile and can be removed.
        let blocks = parse_ssh_config(USER_CONFIG);
        let migrated = migrated_blocks(&env, &config, &blocks);
        assert_eq!(migrated.iter().map(|b| b.pattern.as_str()).collect::<Vec<_>>(), ["github.com"]);
        let cleaned = without_blocks(USER_CONFIG, &migrated);
        assert!(cleaned.starts_with("Include ~/.ssh/config.d/keybund.conf\n\n# Nebenjob Account\nHost nebenjob\n"));
        assert!(!cleaned.contains("privat_ed25519"));
        assert!(!cleaned.contains("Privater Account"));
        assert!(cleaned.contains("Host *.internal"));
        assert!(cleaned.ends_with("    IdentityFile ~/.ssh/foo\n"));
    }

    #[test]
    fn ids_never_collide() {
        let env = Env::with_home("/home/t");
        let text = "Host a\n  IdentityFile ~/.ssh/work_ed25519\nHost b\n  HostName b.example.org\n  IdentityFile ~/.ssh/work2/work_ed25519\n";
        let p = proposals(&env, &Config::default(), text);
        assert_eq!(p.iter().map(|x| x.profile.id.as_str()).collect::<Vec<_>>(), ["work", "work-2"]);
    }

    #[test]
    fn one_profile_per_key_with_several_hosts() {
        let env = Env::with_home("/home/t");
        let text = "Host github.com\n  IdentityFile ~/.ssh/me_ed25519\nHost gitlab.com\n  IdentityFile ~/.ssh/me_ed25519\n  Port 2222\n";
        let p = proposals(&env, &Config::default(), text);
        assert_eq!(p.len(), 1);
        assert_eq!(p[0].blocks, ["github.com", "gitlab.com"]);
        // gitlab.com is shared by many keys: no `Host gitlab.com` block, it works through a folder.
        assert_eq!(p[0].profile.hosts[1].alias, None);
        assert!(p[0].notes.iter().any(|n| n.to_string().contains("erst mit einem Git-Ordner")));
    }
}
