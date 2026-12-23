//! `keybund skill`: instructions for AI agents, built into the binary so
//! that they always describe the commands of this version.

use std::path::{Path, PathBuf};
use std::process::ExitCode;

use anyhow::Result;
use keybund_core::{fsutil, Env};

use crate::ui;

pub const SKILL: &str = include_str!("../skill/SKILL.md");

pub fn print() -> Result<ExitCode> {
    print!("{SKILL}");
    Ok(ExitCode::SUCCESS)
}

/// Writes the skill to `<skills folder>/keybund/SKILL.md`. Running it again
/// after an update replaces the file; what was there is kept as a backup, as
/// the user may have changed it.
pub fn install(env: &Env, dir: Option<&Path>) -> Result<ExitCode> {
    let file = dir.map_or_else(|| claude_skills(env), Path::to_path_buf).join("keybund").join("SKILL.md");
    let shown = env.contract(&file);
    let before = fsutil::read_optional(&file)?;
    if before.as_deref() == Some(SKILL) {
        ui::success(&format!("Skill ist aktuell: {shown}"));
        return Ok(ExitCode::SUCCESS);
    }
    if before.is_some() {
        let backup = fsutil::backup(&file)?;
        ui::hint(&format!("Bisherige Fassung gesichert: {}", env.contract(&backup)));
    }
    fsutil::atomic_write(&file, SKILL, None)?;
    ui::success(&format!("Skill installiert: {shown}"));
    ui::hint("Neue Sitzungen des Agenten benutzen ihn von selbst. Nach einem Update von Keybund erneut ausführen.");
    Ok(ExitCode::SUCCESS)
}

/// Claude Code's folder for personal skills; `CLAUDE_CONFIG_DIR` moves `~/.claude`.
fn claude_skills(env: &Env) -> PathBuf {
    std::env::var_os("CLAUDE_CONFIG_DIR")
        .filter(|d| !d.is_empty())
        .map_or_else(|| env.home.join(".claude"), PathBuf::from)
        .join("skills")
}
