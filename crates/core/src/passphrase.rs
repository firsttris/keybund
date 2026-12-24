//! Setting, changing and removing a key's passphrase with `ssh-keygen`. Keybund only hands the
//! passphrases over; the private key is rewritten by ssh-keygen itself.

use std::fs;
use std::path::PathBuf;
use std::process::{Command, Stdio};

use crate::model::KeyRef;
use crate::{fsutil, process, Env, Error, Result};

/// `ssh-keygen -p`. `old` is empty for a key without passphrase, an empty `new` removes it.
pub fn change(env: &Env, key: &KeyRef, old: &str, new: &str) -> Result<()> {
    let path = env.expand(&key.path);
    if !path.exists() {
        return Err(Error::KeyMissing(key.path.clone()));
    }
    let mut cmd = env.command("ssh-keygen");
    cmd.args(["-p", "-f"]).arg(&path);
    match run(env, cmd, old, new) {
        // SSH_ERR_KEY_WRONG_PASSPHRASE in OpenSSH's ssherr.c.
        Err(Error::ToolFailed { message, .. }) if message.contains("incorrect passphrase") => {
            Err(Error::WrongPassphrase(key.path.clone()))
        }
        result => result,
    }
}

/// Runs ssh-keygen and answers its prompts. A passphrase never goes on the command line (`ps` shows
/// it to every user): ssh-keygen asks a tiny askpass helper, which reads it from the environment
/// that only this user can see.
pub(crate) fn run(env: &Env, mut cmd: Command, old: &str, new: &str) -> Result<()> {
    let helper = askpass_helper(env)?;
    cmd.env("KEYBUND_OLD_PASSPHRASE", old)
        .env("KEYBUND_NEW_PASSPHRASE", new)
        .env("SSH_ASKPASS", helper.join("askpass"))
        .env("SSH_ASKPASS_REQUIRE", "force")
        .stdin(Stdio::null());
    let result = process::stdout(cmd);
    let _ = fs::remove_dir_all(helper);
    result.map(|_| ())
}

/// The prompt is `$1`; only `ssh-keygen -p` asks for an old one (`do_change_passphrase`).
const ASKPASS: &str = r#"#!/bin/sh
case "$1" in
*"old passphrase"*) printf '%s\n' "$KEYBUND_OLD_PASSPHRASE" ;;
*) printf '%s\n' "$KEYBUND_NEW_PASSPHRASE" ;;
esac
"#;

/// A private directory (0700) with the askpass script.
fn askpass_helper(env: &Env) -> Result<PathBuf> {
    static COUNTER: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
    let n = COUNTER.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    fsutil::ensure_dir(&env.config_dir, Some(0o700))?;
    let dir = env.config_dir.join(format!(".askpass-{}-{n}", std::process::id()));
    fs::create_dir(&dir).map_err(|e| Error::io(&dir, e))?;
    fsutil::set_mode(&dir, 0o700)?;
    let script = dir.join("askpass");
    fs::write(&script, ASKPASS).map_err(|e| Error::io(&script, e))?;
    fsutil::set_mode(&script, 0o700)?;
    Ok(dir)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::keygen::{self, GenerateOptions};

    #[test]
    fn sets_changes_and_removes_a_passphrase() {
        if Command::new("ssh-keygen").arg("-?").output().is_err() {
            assert!(std::env::var_os("CI").is_none(), "ssh-keygen is required in CI");
            return;
        }
        let dir = tempfile::tempdir().unwrap();
        let env = Env::with_home(dir.path());
        let path = "~/.ssh/p_ed25519".to_string();
        keygen::generate(&env, &GenerateOptions { path: path.clone(), comment: "c".into(), passphrase: None }).unwrap();
        let key = KeyRef { path: path.clone(), comment: None };
        let opens = |pass: &str| {
            let out = Command::new("ssh-keygen").args(["-y", "-P", pass, "-f"]).arg(env.expand(&path)).output();
            out.unwrap().status.success()
        };
        change(&env, &key, "", "ge heim").unwrap();
        assert!(opens("ge heim") && !opens(""));
        assert_eq!(change(&env, &key, "falsch", "neu").unwrap_err().kind(), "wrong_passphrase");
        // No passphrase given although the key has one.
        assert_eq!(change(&env, &key, "", "neu").unwrap_err().kind(), "wrong_passphrase");
        change(&env, &key, "ge heim", "$(id) \"neu\"").unwrap();
        assert!(opens("$(id) \"neu\""));
        change(&env, &key, "$(id) \"neu\"", "").unwrap();
        assert!(opens(""));
        // The helpers are gone again.
        let left = fs::read_dir(&env.config_dir).unwrap().flatten();
        assert_eq!(left.filter(|e| e.file_name().to_string_lossy().starts_with(".askpass")).count(), 0);
    }
}
