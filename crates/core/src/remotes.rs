//! Remotes over HTTPS: git asks for a user name and a token there, no SSH key takes part. A
//! repository in the right folder with such a remote looks set up and still is not.

use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

use crate::model::{HostEntry, Profile};
use crate::{clone, process, Env, Error, Result};

/// A remote of a repository whose push URL is `http(s)://…`.
#[derive(Debug, Clone, PartialEq)]
pub struct HttpsRemote {
    /// e.g. `origin`.
    pub name: String,
    /// The URL without user name and token: some people keep a token in it, and this is shown.
    pub url: String,
}

/// The URL without `user:token@`, if it is `http(s)://`.
fn without_credentials(url: &str) -> Option<String> {
    let (scheme, rest) = url.split_once("://")?;
    if !["http", "https"].contains(&scheme.to_ascii_lowercase().as_str()) {
        return None;
    }
    let (authority, path) = rest.split_once('/').unwrap_or((rest, ""));
    let host = authority.rsplit_once('@').map_or(authority, |(_, h)| h);
    Some(format!("{scheme}://{host}/{path}"))
}

/// HTTPS remotes of the repository at `dir`. `git remote -v` applies `url.<base>.insteadOf`, so a
/// remote the user rewrites to ssh is not listed; the push URL counts, because fetching over HTTPS
/// and pushing over ssh (`pushurl`) is a setup people choose.
pub fn https_remotes(env: &Env, dir: &Path) -> Vec<HttpsRemote> {
    let mut cmd = env.command("git");
    cmd.arg("-C").arg(dir).args(["remote", "-v"]);
    let out = process::stdout(cmd).unwrap_or_default();
    out.lines()
        .filter_map(|line| {
            let (name, rest) = line.split_once('\t')?;
            let url = rest.split_once(" (push)")?.0;
            Some(HttpsRemote { name: name.to_string(), url: without_credentials(url)? })
        })
        .collect()
}

/// A repository in a key's Git folders whose remote could use the key, but goes over HTTPS.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "specta", derive(specta::Type))]
pub struct HttpsRepo {
    /// The repository, e.g. `~/dev/acme/app`.
    pub path: String,
    pub remote: String,
    /// Without user name and token.
    pub url: String,
    pub ssh_url: String,
}

/// Which remote to switch; the URLs are read again, never taken from the caller.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "specta", derive(specta::Type))]
pub struct RepoRemote {
    pub path: String,
    pub remote: String,
}

/// How deep below a Git folder repositories are looked for (`~/dev/acme/team/group/app`).
const DEPTH: usize = 4;

/// Repositories below `folder`. Nothing is searched inside a repository, in hidden folders and
/// behind symbolic links.
fn find_repos(folder: &Path, depth: usize, out: &mut Vec<PathBuf>) {
    // A folder in a linked worktree or a submodule has `.git` as a file.
    if folder.join(".git").exists() {
        out.push(folder.to_path_buf());
        return;
    }
    if depth == 0 {
        return;
    }
    let Ok(entries) = std::fs::read_dir(folder) else { return };
    let mut dirs: Vec<PathBuf> = entries
        .flatten()
        .filter(|e| e.file_type().is_ok_and(|t| t.is_dir()))
        .filter(|e| {
            let name = e.file_name();
            let name = name.to_string_lossy();
            !name.starts_with('.') && name != "node_modules"
        })
        .map(|e| e.path())
        .collect();
    dirs.sort();
    for dir in dirs {
        find_repos(&dir, depth - 1, out);
    }
}

/// The ssh URL of a repository on one of the key's Git accounts; other hosts are left alone, the
/// key would not get in there.
fn ssh_url(profile: &Profile, https: &str) -> Option<String> {
    let url = clone::parse_url(https).ok()?;
    let host: &HostEntry =
        profile.hosts.iter().find(|h| h.provider.is_git_host() && h.hostname.eq_ignore_ascii_case(&url.host))?;
    let user = host.user.as_deref().unwrap_or("git");
    Some(match host.port.filter(|p| *p != 22) {
        Some(port) => format!("ssh://{user}@{}:{port}/{}", host.hostname, url.path),
        None => format!("{user}@{}:{}", host.hostname, url.path),
    })
}

/// Repositories in the key's Git folders that reach one of its accounts over HTTPS.
pub fn https_repos(env: &Env, profile: &Profile) -> Vec<HttpsRepo> {
    if profile.archived || !profile.hosts.iter().any(|h| h.provider.is_git_host()) {
        return Vec::new();
    }
    let mut repos = Vec::new();
    for folder in &profile.folders {
        find_repos(&env.expand(folder), DEPTH, &mut repos);
    }
    repos
        .iter()
        .flat_map(|repo| {
            https_remotes(env, repo).into_iter().filter_map(|r| {
                let ssh_url = ssh_url(profile, &r.url)?;
                Some(HttpsRepo { path: env.contract(repo), remote: r.name, url: r.url, ssh_url })
            })
        })
        .collect()
}

/// Switches the chosen remotes to ssh and returns what was changed. Only remotes [`https_repos`]
/// finds are touched. A separate push URL is the one that counts, so that one is replaced then.
pub fn switch_to_ssh(env: &Env, profile: &Profile, chosen: &[RepoRemote]) -> Result<Vec<HttpsRepo>> {
    let mut done = Vec::new();
    for repo in https_repos(env, profile) {
        if !chosen.iter().any(|c| c.path == repo.path && c.remote == repo.remote) {
            continue;
        }
        let git = || {
            let mut cmd = env.command("git");
            cmd.arg("-C").arg(env.expand(&repo.path));
            cmd
        };
        let mut push_url = git();
        push_url.args(["config", "--get", &format!("remote.{}.pushurl", repo.remote)]);
        let mut set = git();
        set.args(["remote", "set-url"]);
        if process::output(push_url).is_ok_and(|o| o.status.success()) {
            set.arg("--push");
        }
        set.args(["--", &repo.remote, &repo.ssh_url]);
        process::stdout(set).map_err(|e| match e {
            Error::ToolFailed { tool, message } => {
                Error::ToolFailed { tool, message: format!("{}: {message}", repo.path) }
            }
            e => e,
        })?;
        done.push(repo);
    }
    Ok(done)
}

#[cfg(test)]
mod tests {
    use crate::model::Provider;

    use super::*;

    #[test]
    fn ssh_urls_only_for_the_accounts_of_the_key() {
        let host = |hostname: &str, provider, port| HostEntry {
            hostname: hostname.into(),
            provider,
            port,
            ..Default::default()
        };
        let p = Profile {
            hosts: vec![
                host("github.com", Provider::Github, None),
                host("git.acme.de", Provider::Gitlab, Some(2222)),
                host("nas", Provider::Generic, None),
            ],
            ..Default::default()
        };
        let ssh = |url: &str| ssh_url(&p, url);
        assert_eq!(ssh("https://github.com/a/b.git").as_deref(), Some("git@github.com:a/b.git"));
        assert_eq!(ssh("https://GitHub.com/a/b/").as_deref(), Some("git@github.com:a/b"));
        // The port of the web server says nothing about sshd; the account's own does.
        assert_eq!(ssh("https://git.acme.de:8443/t/x.git").as_deref(), Some("ssh://git@git.acme.de:2222/t/x.git"));
        assert_eq!(ssh("https://codeberg.org/a/b.git"), None);
        assert_eq!(ssh("https://nas/a/b.git"), None);
    }

    #[test]
    fn never_shows_a_token() {
        assert_eq!(
            without_credentials("https://me:ghp_secret@github.com/a/b.git").as_deref(),
            Some("https://github.com/a/b.git")
        );
        assert_eq!(without_credentials("HTTPS://github.com/a/b").as_deref(), Some("HTTPS://github.com/a/b"));
        assert_eq!(without_credentials("git@github.com:a/b.git"), None);
        assert_eq!(without_credentials("ssh://git@github.com/a/b.git"), None);
    }
}
