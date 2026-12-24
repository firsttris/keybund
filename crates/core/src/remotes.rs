//! Remotes over HTTPS: git asks for a user name and a token there, no SSH key takes part. A
//! repository in the right folder with such a remote looks set up and still is not.

use std::path::Path;

use crate::{process, Env};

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

#[cfg(test)]
mod tests {
    use super::*;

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
