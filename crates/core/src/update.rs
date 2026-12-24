//! Is there a newer version? Only asked when the user switched it on (`check_updates`): Keybund
//! makes no connection of its own accord. Git lists the release tags, so no HTTP client is needed.

use std::process::{Command, Stdio};
use std::time::Duration;

use crate::{process, Env, Error, Result};

const REPO: &str = "https://github.com/firsttris/keybund.git";
const TIMEOUT: Duration = Duration::from_secs(20);

/// The newest released version if it is newer than this one.
pub fn check(env: &Env) -> Result<Option<String>> {
    newer_in(env, REPO, env!("CARGO_PKG_VERSION"))
}

fn newer_in(env: &Env, repo: &str, current: &str) -> Result<Option<String>> {
    let out = process::output_timeout(list_tags(env, repo), TIMEOUT)?;
    if !out.status.success() {
        let message = String::from_utf8_lossy(&out.stderr).trim().to_string();
        return Err(Error::ToolFailed { tool: "git".into(), message });
    }
    Ok(newest(&String::from_utf8_lossy(&out.stdout), current))
}

fn list_tags(env: &Env, repo: &str) -> Command {
    let mut cmd = env.command("git");
    // The tags are public: an `insteadOf` in the user's config must not turn this into a login with
    // one of their keys, and nobody is asked for a password.
    cmd.args(["-c", "protocol.ssh.allow=never", "-c", "credential.helper=", "ls-remote", "--tags", "--refs", "--"]);
    cmd.args([repo, "v*"]).env("GIT_TERMINAL_PROMPT", "0").env("GIT_ASKPASS", "true").stdin(Stdio::null());
    // Not in a repository, whose own config would apply.
    cmd.current_dir("/");
    cmd
}

fn parse(version: &str) -> Option<[u64; 3]> {
    let parts: Vec<u64> = version.split('.').map(|p| p.parse().ok()).collect::<Option<_>>()?;
    parts.try_into().ok()
}

/// The highest `refs/tags/vX.Y.Z` above `current`; other tags (pre-releases) don't count.
fn newest(tags: &str, current: &str) -> Option<String> {
    let current = parse(current)?;
    let versions = tags.lines().filter_map(|l| parse(l.split_once("refs/tags/v")?.1.trim()));
    versions.max().filter(|v| *v > current).map(|[a, b, c]| format!("{a}.{b}.{c}"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn compares_versions_as_numbers() {
        let tags = "a\trefs/tags/v0.1.9\nb\trefs/tags/v0.1.13\nc\trefs/tags/v0.2.0-rc1\nd\trefs/tags/vscode\n";
        assert_eq!(newest(tags, "0.1.9").as_deref(), Some("0.1.13"));
        assert_eq!(newest(tags, "0.1.13"), None);
        assert_eq!(newest(tags, "0.2.0"), None);
        assert_eq!(newest("", "0.1.0"), None);
    }

    #[test]
    fn reads_the_tags_with_git_and_never_logs_in_with_ssh() {
        let dir = tempfile::tempdir().unwrap();
        let env = Env::with_home(dir.path());
        let repo = dir.path().join("repo");
        let git = |args: &[&str]| {
            let id = ["-c", "user.name=t", "-c", "user.email=t@example.org", "-c", "commit.gpgsign=false"];
            let out = env.command("git").arg("-C").arg(&repo).args(id).args(args).output().unwrap();
            assert!(out.status.success(), "{}", String::from_utf8_lossy(&out.stderr));
        };
        std::fs::create_dir(&repo).unwrap();
        git(&["init", "-q"]);
        git(&["commit", "-q", "--allow-empty", "-m", "x"]);
        git(&["tag", "v1.2.3"]);
        let url = repo.display().to_string();
        assert_eq!(newer_in(&env, &url, "1.2.2").unwrap().as_deref(), Some("1.2.3"));
        assert_eq!(newer_in(&env, &url, "1.2.3").unwrap(), None);

        std::fs::write(env.home.join(".gitconfig"), "[url \"git@example.invalid:\"]\n\tinsteadOf = https://x.test/\n")
            .unwrap();
        let err = newer_in(&env, "https://x.test/repo.git", "1.0.0").unwrap_err().to_string();
        assert!(err.contains("ssh") && err.contains("not allowed"), "{err}");
    }
}
