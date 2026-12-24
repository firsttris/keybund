//! `keybund passphrase`: ssh-keygen asks for the old and the new one on the terminal itself.

use std::process::ExitCode;

use anyhow::{bail, Context, Result};
use keybund_core::{store, Env, Error};

use super::interactive;
use crate::ui;

pub fn passphrase(env: &Env, id: &str) -> Result<ExitCode> {
    let config = store::load(env)?;
    let key = &config.profile(id)?.key;
    let path = env.expand(&key.path);
    if !path.exists() {
        return Err(Error::KeyMissing(key.path.clone()).into());
    }
    if !interactive() {
        bail!("A passphrase can only be changed on a terminal");
    }
    let status = env.command("ssh-keygen").args(["-p", "-f"]).arg(&path).status().context("ssh-keygen")?;
    if !status.success() {
        return Ok(ExitCode::FAILURE);
    }
    ui::success(&format!("Passphrase of {} changed", key.path));
    Ok(ExitCode::SUCCESS)
}
