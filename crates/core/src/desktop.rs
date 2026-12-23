//! Opening a URL in the user's browser, or a server in the terminal or file
//! manager, from the CLI, the AppImage or a development container
//! (toolbox/distrobox).
//!
//! Plain `xdg-open` fails in two common setups: inside a toolbox there is
//! usually no `xdg-open` and no access to the host's browser, and an
//! AppImage passes its own library and data paths (`APPDIR`,
//! `XDG_DATA_DIRS`, GTK variables) on to the browser it starts.

use std::ffi::{OsStr, OsString};
use std::path::Path;
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

use crate::{Error, Result};

/// Variables an AppImage sets that must not reach other programs.
const APPIMAGE_VARS: &[&str] = &["APPDIR", "APPIMAGE", "ARGV0", "OWD", "APPIMAGE_SILENT_INSTALL"];

/// Environment for the opener: everything that points into the AppImage is
/// dropped, path lists lose their AppImage entries.
pub fn clean_env(vars: impl IntoIterator<Item = (OsString, OsString)>) -> Vec<(OsString, OsString)> {
    let vars: Vec<(OsString, OsString)> = vars.into_iter().collect();
    let appdir = vars.iter().find(|(k, _)| k == "APPDIR").map(|(_, v)| v.to_string_lossy().into_owned());
    vars.into_iter()
        .filter(|(k, _)| !APPIMAGE_VARS.iter().any(|a| k == OsStr::new(a)))
        .filter_map(|(k, v)| {
            let Some(appdir) = appdir.as_deref().filter(|a| !a.is_empty()) else { return Some((k, v)) };
            let value = v.to_string_lossy();
            if !value.contains(appdir) {
                return Some((k, v));
            }
            // A path list keeps its other entries, a single path is dropped.
            let rest: Vec<&str> = value.split(':').filter(|p| !p.is_empty() && !p.starts_with(appdir)).collect();
            (value.contains(':') && !rest.is_empty()).then(|| (k, OsString::from(rest.join(":"))))
        })
        .collect()
}

/// `true` inside a toolbox or distrobox container.
pub fn in_container(vars: &[(OsString, OsString)]) -> bool {
    let has = |name: &str| vars.iter().any(|(k, _)| k == name);
    has("TOOLBOX_PATH") || has("CONTAINER_ID") || Path::new("/run/.containerenv").exists()
}

/// The commands to try, in order.
pub fn opener_commands(url: &str, vars: Vec<(OsString, OsString)>, container: bool) -> Vec<Command> {
    let make = |program: &str, args: &[&str]| {
        let mut cmd = Command::new(program);
        cmd.args(args).arg(url).env_clear().envs(vars.iter().map(|(k, v)| (k, v)));
        cmd
    };
    let mut commands = Vec::new();
    if container {
        commands.push(make("flatpak-spawn", &["--host", "xdg-open"]));
        commands.push(make("distrobox-host-exec", &["xdg-open"]));
    }
    commands.push(make("xdg-open", &[]));
    commands.push(make("gio", &["open"]));
    commands
}

/// Opens an `https://` URL in the default browser.
pub fn open_url(url: &str) -> Result<()> {
    if !url.starts_with("https://") {
        return Err(Error::NotHttps(url.to_string()));
    }
    let vars = clean_env(std::env::vars_os());
    let container = in_container(&vars);
    if cfg!(target_os = "macos") {
        return run(Command::new("open").arg(url), Duration::from_secs(5));
    }
    if cfg!(windows) {
        return run(Command::new("cmd").args(["/C", "start", ""]).arg(url), Duration::from_secs(5));
    }
    first_working(opener_commands(url, vars, container), Duration::from_secs(5), "xdg-open")
}

/// Runs the commands until one works. The error is the one of a program
/// that is there but failed; if none is installed, `tool` is missing.
fn first_working(commands: Vec<Command>, grace: Duration, tool: &str) -> Result<()> {
    let mut failed = None;
    for mut cmd in commands {
        match run(&mut cmd, grace) {
            Ok(()) => return Ok(()),
            Err(Error::ToolMissing(_)) => {}
            Err(e) => failed = Some(e),
        }
    }
    Err(failed.unwrap_or_else(|| Error::ToolMissing(tool.into())))
}

/// `sftp://nas`, with an IPv6 address in brackets. The name is the one of
/// the `Host` block, so user, port and key come from the ssh config.
fn server_url(scheme: &str, name: &str) -> String {
    if name.contains(':') {
        return format!("{scheme}://[{name}]");
    }
    let encoded: String = name
        .bytes()
        .map(|b| match b {
            b'a'..=b'z' | b'A'..=b'Z' | b'0'..=b'9' | b'-' | b'.' | b'_' | b'~' => (b as char).to_string(),
            _ => format!("%{b:02X}"),
        })
        .collect();
    format!("{scheme}://{encoded}")
}

/// Terminals and the option after which they take a command. The first two
/// are the user's choice: the Default Terminal Execution Specification and
/// Debian's alternatives.
const TERMINALS: &[(&str, &[&str])] = &[
    ("xdg-terminal-exec", &[]),
    ("x-terminal-emulator", &["-e"]),
    ("konsole", &["-e"]),
    ("ptyxis", &["--"]),
    ("gnome-terminal", &["--"]),
    ("kgx", &["--"]),
    ("xfce4-terminal", &["-x"]),
    ("kitty", &[]),
    ("alacritty", &["-e"]),
    ("foot", &[]),
    ("xterm", &["-e"]),
];

/// ssh exits with 255 for its own errors, else with the remote command's
/// code: only then the window stays open, or nobody could read the error.
/// The name is an argument (`$1`), never part of the script.
const SSH_SCRIPT: &str =
    r#"ssh -- "$1"; code=$?; if [ "$code" -eq 255 ]; then printf '\n[ssh: 255] Enter ⏎ '; read -r _; fi; exit "$code""#;

/// The commands that open `ssh <name>` in a terminal, in the order to try.
fn terminal_commands(name: &str, vars: &[(OsString, OsString)], container: bool) -> Vec<Command> {
    let prefixes: &[&[&str]] =
        if container { &[&["flatpak-spawn", "--host"], &["distrobox-host-exec"], &[]] } else { &[&[]] };
    let mut commands = Vec::new();
    for prefix in prefixes {
        for (terminal, options) in TERMINALS {
            let argv: Vec<&str> = [*prefix, &[*terminal], *options, &["sh", "-c", SSH_SCRIPT, "sh", name]].concat();
            let mut cmd = Command::new(argv[0]);
            cmd.args(&argv[1..]).env_clear().envs(vars.iter().map(|(k, v)| (k, v)));
            commands.push(cmd);
        }
    }
    commands
}

/// Opens `ssh <name>` in the user's terminal. `name` is a validated alias
/// or hostname (`store::validate`).
pub fn open_terminal(name: &str) -> Result<()> {
    if cfg!(target_os = "macos") {
        // Terminal (or iTerm, if it is the handler) runs `ssh <name>` itself.
        return run(Command::new("open").arg(server_url("ssh", name)), Duration::from_secs(5));
    }
    let vars = clean_env(std::env::vars_os());
    let container = in_container(&vars);
    first_working(terminal_commands(name, &vars, container), Duration::from_secs(1), "xdg-terminal-exec")
}

/// Opens `sftp://<name>` in the file manager.
pub fn open_files(name: &str) -> Result<()> {
    let url = server_url("sftp", name);
    if cfg!(target_os = "macos") {
        // Finder has no sftp: this needs a client such as Cyberduck.
        return run(Command::new("open").arg(url), Duration::from_secs(5));
    }
    let vars = clean_env(std::env::vars_os());
    let container = in_container(&vars);
    let mut commands = opener_commands(&url, vars.clone(), container);
    // GNOME & co. register no handler for sftp, their file managers know it.
    for manager in ["nautilus", "nemo", "caja", "thunar"] {
        let mut cmd = Command::new(manager);
        cmd.arg(&url).env_clear().envs(vars.iter().map(|(k, v)| (k, v)));
        commands.push(cmd);
    }
    first_working(commands, Duration::from_secs(2), "xdg-open")
}

/// Runs an opener. It counts as successful if it exits with 0 or is still
/// running after `grace` (some openers stay alive with the browser).
fn run(cmd: &mut Command, grace: Duration) -> Result<()> {
    let program = cmd.get_program().to_string_lossy().into_owned();
    let mut child = cmd.stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null()).spawn().map_err(|e| {
        if e.kind() == std::io::ErrorKind::NotFound {
            Error::ToolMissing(program.clone())
        } else {
            Error::ToolFailed { tool: program.clone(), message: e.to_string() }
        }
    })?;
    let start = Instant::now();
    loop {
        match child.try_wait() {
            Ok(Some(status)) if status.success() => return Ok(()),
            Ok(Some(status)) => {
                return Err(Error::ToolFailed { tool: program, message: format!("Exit-Code {status}") });
            }
            Ok(None) if start.elapsed() >= grace => return Ok(()),
            Ok(None) => std::thread::sleep(Duration::from_millis(50)),
            Err(e) => return Err(Error::ToolFailed { tool: program, message: e.to_string() }),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn vars(list: &[(&str, &str)]) -> Vec<(OsString, OsString)> {
        list.iter().map(|(k, v)| (OsString::from(k), OsString::from(v))).collect()
    }

    fn get<'a>(vars: &'a [(OsString, OsString)], key: &str) -> Option<&'a str> {
        vars.iter().find(|(k, _)| k == key).and_then(|(_, v)| v.to_str())
    }

    #[test]
    fn strips_appimage_environment() {
        let cleaned = clean_env(vars(&[
            ("APPDIR", "/tmp/.mount_Keybund"),
            ("APPIMAGE", "/home/t/Keybund.AppImage"),
            ("XDG_DATA_DIRS", "/tmp/.mount_Keybund/usr/share:/usr/local/share:/usr/share"),
            ("GTK_PATH", "/tmp/.mount_Keybund/usr/lib/gtk-3.0"),
            ("GIO_MODULE_DIR", "/tmp/.mount_Keybund/usr/lib/gio/modules"),
            ("LD_LIBRARY_PATH", "/tmp/.mount_Keybund/usr/lib"),
            ("PATH", "/tmp/.mount_Keybund/usr/bin:/usr/bin"),
            ("HOME", "/home/t"),
            ("DISPLAY", ":0"),
        ]));
        assert_eq!(get(&cleaned, "XDG_DATA_DIRS"), Some("/usr/local/share:/usr/share"));
        assert_eq!(get(&cleaned, "PATH"), Some("/usr/bin"));
        assert_eq!(get(&cleaned, "HOME"), Some("/home/t"));
        assert_eq!(get(&cleaned, "DISPLAY"), Some(":0"));
        for gone in ["APPDIR", "APPIMAGE", "GTK_PATH", "GIO_MODULE_DIR", "LD_LIBRARY_PATH"] {
            assert_eq!(get(&cleaned, gone), None, "{gone}");
        }
    }

    #[test]
    fn leaves_a_normal_environment_alone() {
        let input = vars(&[("PATH", "/usr/bin"), ("XDG_DATA_DIRS", "/usr/share"), ("LD_LIBRARY_PATH", "/opt/x")]);
        assert_eq!(clean_env(input.clone()), input);
    }

    #[test]
    fn container_uses_the_host_first() {
        let names = |cmds: Vec<Command>| -> Vec<String> {
            cmds.iter()
                .map(|c| {
                    let mut parts = vec![c.get_program().to_string_lossy().into_owned()];
                    parts.extend(c.get_args().map(|a| a.to_string_lossy().into_owned()));
                    parts.join(" ")
                })
                .collect()
        };
        let url = "https://github.com/settings/ssh/new";
        assert_eq!(
            names(opener_commands(url, vec![], true)),
            [
                format!("flatpak-spawn --host xdg-open {url}"),
                format!("distrobox-host-exec xdg-open {url}"),
                format!("xdg-open {url}"),
                format!("gio open {url}"),
            ]
        );
        assert_eq!(names(opener_commands(url, vec![], false))[0], format!("xdg-open {url}"));
        assert!(in_container(&vars(&[("TOOLBOX_PATH", "/usr/bin/toolbox")])));
    }

    #[test]
    fn server_urls() {
        assert_eq!(server_url("sftp", "nas"), "sftp://nas");
        assert_eq!(server_url("sftp", "my_nas.local"), "sftp://my_nas.local");
        assert_eq!(server_url("ssh", "fe80::1"), "ssh://[fe80::1]");
        assert_eq!(server_url("sftp", "a/b@c"), "sftp://a%2Fb%40c");
    }

    #[test]
    fn a_terminal_gets_the_name_as_an_argument() {
        let argv = |c: &Command| -> Vec<String> {
            std::iter::once(c.get_program()).chain(c.get_args()).map(|a| a.to_string_lossy().into_owned()).collect()
        };
        let cmds = terminal_commands("a;reboot", &[], false);
        assert_eq!(argv(&cmds[0]), ["xdg-terminal-exec", "sh", "-c", SSH_SCRIPT, "sh", "a;reboot"]);
        assert_eq!(argv(&cmds[2])[..3], ["konsole", "-e", "sh"]);
        assert!(!SSH_SCRIPT.contains("reboot"));
        let cmds = terminal_commands("nas", &[], true);
        assert_eq!(argv(&cmds[0])[..3], ["flatpak-spawn", "--host", "xdg-terminal-exec"]);
        assert_eq!(cmds.len(), 3 * TERMINALS.len());
    }

    /// The whole way with stand-ins: the first terminal is missing, the next
    /// one runs the script, and ssh gets the name untouched.
    #[cfg(unix)]
    #[test]
    fn opens_ssh_in_the_first_terminal_there_is() {
        let dir = tempfile::tempdir().unwrap();
        let log = dir.path().join("log");
        let script = |name: &str, body: &str| {
            crate::fsutil::write_test_script(&dir.path().join(name), &format!("#!/bin/sh\n{body}\n"));
        };
        script("konsole", "shift; exec \"$@\"");
        script("ssh", &format!("echo \"$#:$1:$2\" >> '{}'", log.display()));
        // Only the stand-ins and sh: no terminal of the computer the test runs on.
        std::os::unix::fs::symlink("/bin/sh", dir.path().join("sh")).unwrap();
        let env = vars(&[("PATH", &dir.path().display().to_string())]);
        first_working(terminal_commands("a;b$c", &env, false), Duration::from_secs(5), "x").unwrap();
        assert_eq!(std::fs::read_to_string(&log).unwrap(), "2:--:a;b$c\n");

        let empty = tempfile::tempdir().unwrap();
        let env = vars(&[("PATH", &empty.path().display().to_string())]);
        let err = first_working(terminal_commands("nas", &env, false), Duration::from_secs(5), "xdg-terminal-exec");
        assert!(matches!(err, Err(Error::ToolMissing(t)) if t == "xdg-terminal-exec"));
    }

    #[test]
    fn rejects_non_https() {
        assert!(open_url("file:///etc/passwd").is_err());
        assert!(open_url("javascript:alert(1)").is_err());
    }

    #[cfg(unix)]
    #[test]
    fn falls_back_when_an_opener_fails() {
        let dir = tempfile::tempdir().unwrap();
        let log = dir.path().join("log");
        let script = |name: &str, code: i32| {
            crate::fsutil::write_test_script(
                &dir.path().join(name),
                &format!("#!/bin/sh\necho \"{name} $@ APPDIR=$APPDIR\" >> '{}'\nexit {code}\n", log.display()),
            );
        };
        script("xdg-open", 3);
        script("gio", 0);
        let path = format!("{}:/usr/bin:/bin", dir.path().display());
        let env = clean_env(vars(&[("PATH", &path), ("APPDIR", "/tmp/.mount_x")]));
        let mut ok = false;
        for mut cmd in opener_commands("https://example.org", env, false) {
            if run(&mut cmd, Duration::from_secs(5)).is_ok() {
                ok = true;
                break;
            }
        }
        assert!(ok);
        let log = std::fs::read_to_string(&log).unwrap();
        assert_eq!(log, "xdg-open https://example.org APPDIR=\ngio open https://example.org APPDIR=\n");
    }
}
