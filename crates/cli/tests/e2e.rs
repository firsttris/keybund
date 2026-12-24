//! End-to-end: the complete life cycle of two customer projects on the
//! same host, driven only through the `keybund` binary and checked with the
//! real git.

mod common;

use std::fs;
use std::process::Stdio;

use common::{has_tools, Sandbox};
use predicates::prelude::*;

#[test]
fn two_customers_on_github_full_lifecycle() {
    if !has_tools() {
        return;
    }
    let sb = Sandbox::new();
    fs::create_dir_all(sb.path(".ssh")).unwrap();
    fs::write(sb.path(".ssh/config"), "Host github.com\n    IdentityFile ~/.ssh/id_rsa\n").unwrap();
    fs::write(sb.path(".gitconfig"), "[user]\n\tname = Global\n\temail = global@example.org\n").unwrap();

    // 1. Two projects on github.com, a private default and a server.
    sb.new_profile(
        "Privat",
        &[
            "--provider",
            "github",
            "--folder",
            "~/dev/privat",
            "--git-name",
            "T",
            "--git-email",
            "t@privat.de",
            "--sign",
            "--default",
        ],
    );
    sb.new_profile(
        "Kunde A",
        &["--provider", "github", "--folder", "~/dev/kunde-a", "--git-name", "T", "--git-email", "t@kunde-a.de"],
    );
    sb.new_profile(
        "Kunde B",
        &["--provider", "github", "--folder", "~/dev/kunde-b", "--git-name", "T", "--git-email", "t@kunde-b.de"],
    );
    sb.new_profile(
        "Server",
        &["--provider", "generic", "--host", "10.0.0.5", "--alias", "meinserver", "--user", "admin", "--port", "2222"],
    );

    sb.cmd().arg("list").assert().success().stdout(
        predicate::str::contains("Kunde A (kunde-a)")
            .and(predicate::str::contains("meinserver → 10.0.0.5"))
            .and(predicate::str::contains("SHA256:")),
    );

    // 2. The user's own files got exactly one include line each, plus a backup.
    let ssh = sb.read(".ssh/config");
    assert!(ssh.starts_with("Include ~/.ssh/config.d/keybund.conf\n"));
    assert!(ssh.contains("Host github.com\n    IdentityFile ~/.ssh/id_rsa"));
    assert!(sb.path(".ssh/config.keybund-backup").exists());
    assert!(sb.read(".gitconfig").starts_with("[user]\n\tname = Global"));

    // 3. Git picks the right key and identity per folder.
    for (id, mail) in [("kunde-a", "t@kunde-a.de"), ("kunde-b", "t@kunde-b.de"), ("privat", "t@privat.de")] {
        let repo = sb.path(&format!("dev/{id}/repo"));
        fs::create_dir_all(&repo).unwrap();
        sb.git(&repo, &["init", "-q"]);
        assert_eq!(sb.git(&repo, &["config", "core.sshCommand"]), common::ssh_command(&format!("~/.ssh/{id}_ed25519")));
        assert_eq!(sb.git(&repo, &["config", "user.email"]), mail);
    }
    assert_eq!(sb.git(&sb.path("dev/privat/repo"), &["config", "commit.gpgsign"]), "true");

    // 4. which explains the resolution.
    sb.cmd().args(["which", "~/dev/kunde-b/repo"]).assert().success().stdout(
        predicate::str::contains("~/.ssh/kunde-b_ed25519")
            .and(predicate::str::contains(format!("includeIf \"{}\"", common::gitdir("~/dev/kunde-b/"))))
            .and(predicate::str::contains("t@kunde-b.de")),
    );

    // 5. doctor finds the pre-existing global github.com entry.
    sb.cmd().arg("doctor").assert().code(1).stdout(predicate::str::contains("Global entry for github.com"));

    // 6. Clone into the right profile (git's insteadOf redirects to a local remote).
    let remote = sb.dir.path().join("remote");
    fs::create_dir_all(&remote).unwrap();
    sb.git(&remote, &["init", "-q", "--bare", "portal.git"]);
    let global = sb.read(".gitconfig");
    fs::write(
        sb.path(".gitconfig"),
        format!("{global}[url \"{}/\"]\n\tinsteadOf = git@github.com:team/\n", remote.display()),
    )
    .unwrap();
    sb.cmd()
        .args(["clone", "git@github.com:team/portal.git"])
        .assert()
        .failure()
        .stderr(predicate::str::contains("Several keys use github.com"));
    sb.cmd().args(["clone", "git@github.com:team/portal.git", "--profile", "kunde-a"]).assert().success();
    let cloned = sb.path("dev/kunde-a/portal");
    assert!(cloned.join(".git").is_dir());
    assert_eq!(sb.git(&cloned, &["config", "user.email"]), "t@kunde-a.de");

    // 7. Offboarding Kunde B.
    sb.cmd()
        .args(["archive", "kunde-b", "--yes"])
        .assert()
        .success()
        .stdout(predicate::str::contains("https://github.com/settings/keys"));
    assert!(sb.path(".ssh/archive/kunde-b_ed25519").exists());
    assert!(!sb.path(".config/keybund/git/kunde-b.gitconfig").exists());
    assert!(!sb.read(".config/keybund/git/index.gitconfig").contains("kunde-b"));
    sb.cmd().arg("list").assert().success().stdout(predicate::str::contains("Kunde B").not());
    sb.cmd().args(["list", "--all"]).assert().success().stdout(predicate::str::contains("archived"));

    // 8. Everything is in sync; a second apply changes nothing.
    sb.cmd().args(["apply", "--dry-run"]).assert().success().stdout(predicate::str::contains("Configs are up to date"));
}

#[test]
fn doctor_fix_repairs_permissions_and_include() {
    if !has_tools() || cfg!(not(unix)) {
        return;
    }
    let sb = Sandbox::new();
    sb.new_profile("P", &["--provider", "github", "--folder", "~/dev/p", "--git-name", "T", "--git-email", "t@p.de"]);
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        fs::set_permissions(sb.path(".ssh/p_ed25519"), fs::Permissions::from_mode(0o644)).unwrap();
        let ssh = sb.read(".ssh/config").replace("Include ~/.ssh/config.d/keybund.conf\n", "");
        fs::write(sb.path(".ssh/config"), format!("Host x\n    User y\n{ssh}Include ~/.ssh/config.d/keybund.conf\n"))
            .unwrap();

        sb.cmd().arg("doctor").assert().code(1).stdout(
            predicate::str::contains("The Include is not at the top")
                .and(predicate::str::contains("too open permissions")),
        );
        // The sandbox has no ssh-agent, so doctor still reports that one hint.
        sb.cmd().args(["doctor", "--fix"]).assert().stdout(
            predicate::str::contains("✓ The Include is at the top")
                .and(predicate::str::contains("✓ Private keys have permissions 600"))
                .and(predicate::str::contains("✓ Configs are up to date")),
        );
        assert_eq!(fs::metadata(sb.path(".ssh/p_ed25519")).unwrap().permissions().mode() & 0o777, 0o600);
        assert!(sb.read(".ssh/config").starts_with("Include ~/.ssh/config.d/keybund.conf\n"));
    }
}

/// A real user with a NAS: from the first contact (host key) over putting the
/// key on the server to the connection test and git over ssh – all through
/// the binary, against a throw-away `sshd`, with the generated `Host` block
/// doing the work. Plus the folder rules a real checkout tree exercises:
/// symlinks, a sibling folder with the same prefix, repos outside every folder.
#[test]
#[cfg(unix)]
fn a_server_from_first_contact_to_git_over_ssh() {
    use common::{sshd_path, start_sshd, user};
    if !has_tools() {
        return;
    }
    let Some(sshd) = sshd_path() else { return };
    let sb = Sandbox::new();
    sb.ssh_shim();
    sb.real_keyscan();
    fs::create_dir_all(sb.path(".ssh")).unwrap();
    fs::write(sb.path(".gitconfig"), "[user]\n\tname = Global\n\temail = global@example.org\n").unwrap();

    // The user already reaches the server with their old default key.
    let old_key = sb.path(".ssh/id_ed25519");
    assert!(std::process::Command::new("ssh-keygen")
        .args(["-q", "-t", "ed25519", "-N", "", "-C", "old", "-f"])
        .arg(&old_key)
        .status()
        .unwrap()
        .success());
    let server = sb.dir.path().join("server");
    fs::create_dir_all(&server).unwrap();
    let authorized = server.join("authorized_keys");
    fs::write(&authorized, sb.read(".ssh/id_ed25519.pub")).unwrap();
    let (_sshd, port) = start_sshd(&sshd, &server, &authorized);
    let port_s = port.to_string();
    let me = user();

    // 1. A key for the NAS, a private default with a folder.
    sb.new_profile(
        "Privat",
        &["--provider", "github", "--folder", "~/dev/privat", "--git-email", "t@privat.de", "--default"],
    );
    sb.new_profile(
        "NAS",
        &["--provider", "generic", "--host", "127.0.0.1", "--alias", "nas", "--user", &me, "--port", &port_s],
    );
    let nas_pub = sb.read(".ssh/nas_ed25519.pub");
    assert!(nas_pub.starts_with("ssh-ed25519 "));

    // 2. ssh resolves the alias and the IP to the same key, user and port.
    for target in ["nas", "127.0.0.1", &format!("{me}@127.0.0.1")] {
        let g = sb.ssh_g(target);
        assert!(g.contains(&format!("\nuser {me}\n")), "{target}: {g}");
        assert!(g.contains("\nhostname 127.0.0.1\n"), "{target}: {g}");
        assert!(g.contains(&format!("\nport {port}\n")), "{target}: {g}");
        assert!(g.contains("\nidentitiesonly yes\n"), "{target}: {g}");
        assert!(g.contains(&format!("\nidentityfile {}\n", sb.path(".ssh/nas_ed25519").display())), "{target}: {g}");
        // The server's host key goes to the key's own file; the global one still counts.
        assert!(
            g.contains(&format!(
                "\nuserknownhostsfile {} {}\n",
                sb.path(".ssh/known_hosts.d/nas").display(),
                sb.path(".ssh/known_hosts").display()
            )),
            "{target}: {g}"
        );
    }
    // Other hosts keep ssh's defaults: no Keybund key leaks there.
    assert!(sb.ssh_g("example.org").contains("\nidentitiesonly no\n"));

    // 3. First contact: without a terminal the host key must be confirmed explicitly.
    sb.cmd().args(["test", "nas"]).assert().code(1).stderr(predicate::str::contains("keybund trust nas"));
    assert!(!sb.path(".ssh/known_hosts.d/nas").exists());
    sb.cmd()
        .args(["trust", "nas", "--yes"])
        .assert()
        .success()
        .stdout(predicate::str::contains("SHA256:").and(predicate::str::contains("known_hosts.d/nas")));
    let known = sb.read(".ssh/known_hosts.d/nas");
    assert!(known.starts_with(&format!("[127.0.0.1]:{port} ssh-ed25519 ")), "{known}");

    // 4. The server does not know the new key yet: the test says so and points to install-key.
    sb.cmd().args(["test", "nas"]).assert().code(1).stdout(
        predicate::str::contains("The server does not know this key").and(predicate::str::contains("install-key nas")),
    );

    // 5. install-key logs in with what already works and appends the key once.
    sb.cmd().args(["install-key", "nas"]).assert().success().stdout(predicate::str::contains("Key added on"));
    let lines: Vec<String> = fs::read_to_string(&authorized).unwrap().lines().map(String::from).collect();
    assert_eq!(lines.len(), 2, "{lines:?}");
    assert_eq!(lines[1], nas_pub.trim());
    sb.cmd().args(["install-key", "nas"]).assert().success().stdout(predicate::str::contains("was already on"));
    assert_eq!(fs::read_to_string(&authorized).unwrap().lines().count(), 2);

    // 6. Now the connection test proves this key logs in, and remembers it.
    sb.cmd().args(["test", "nas"]).assert().success().stdout(predicate::str::contains("Login successful"));
    let last = sb.read(".config/keybund/last-tests.json");
    assert!(last.contains("\"nas\"") && last.contains("\"success\": true"), "{last}");
    sb.cmd().arg("list").assert().success().stdout(predicate::str::contains("nas → 127.0.0.1"));

    // 7. git over ssh through the alias: the generated Host block carries key, user and port.
    let remote = server.join("remote.git");
    sb.git(&server, &["init", "-q", "--bare", "remote.git"]);
    sb.git(&sb.home, &["ls-remote", &format!("ssh://nas{}", remote.display())]);

    // 8. Access revoked on the server: the test fails again instead of pretending.
    fs::write(&authorized, sb.read(".ssh/id_ed25519.pub")).unwrap();
    sb.cmd()
        .args(["test", "nas"])
        .assert()
        .code(1)
        .stdout(predicate::str::contains("The server does not know this key"));
    assert!(sb.read(".config/keybund/last-tests.json").contains("\"success\": false"));

    // 9. Folder rules on a real checkout tree.
    let repo = |rel: &str| {
        let dir = sb.path(rel);
        fs::create_dir_all(&dir).unwrap();
        sb.git(&dir, &["init", "-q"]);
        dir
    };
    let privat = repo("dev/privat/app");
    let sibling = repo("dev/privat-old/app"); // same prefix, not inside the folder
    let outside = repo("Downloads/quick");
    std::os::unix::fs::symlink(sb.path("dev/privat"), sb.path("work")).unwrap();
    sb.git(&privat, &["commit", "-q", "--allow-empty", "-m", "init"]);
    sb.git(&privat, &["worktree", "add", "-q", &sb.path("dev/privat/app-wt").display().to_string()]);
    let email = |dir: &std::path::Path| sb.git(dir, &["config", "user.email"]);
    assert_eq!(email(&privat), "t@privat.de");
    assert_eq!(email(&sb.path("work/app")), "t@privat.de", "through a symlink");
    assert_eq!(email(&sb.path("dev/privat/app-wt")), "t@privat.de", "in a linked worktree");
    assert_eq!(email(&sibling), "global@example.org", "a sibling with the same prefix");
    assert_eq!(email(&outside), "global@example.org");
    // The default key applies to git everywhere, the folder key inside the folder.
    assert!(sb.git(&outside, &["config", "core.sshCommand"]).contains("privat_ed25519"));
    assert!(sb.git(&sibling, &["config", "core.sshCommand"]).contains("privat_ed25519"));
    sb.cmd()
        .args(["which", "~/work/app"])
        .assert()
        .success()
        .stdout(predicate::str::contains(format!("includeIf \"{}\"", common::gitdir("~/dev/privat/"))));
    sb.cmd().args(["which", "nas"]).assert().success().stdout(
        predicate::str::contains("nas_ed25519").and(predicate::str::contains(format!("{me}@127.0.0.1:{port}"))),
    );

    // 10. The key is replaced: the old one logs in and adds the new one, then the switch.
    sb.cmd().args(["install-key", "nas"]).assert().success();
    fs::remove_file(sb.path(".ssh/id_ed25519")).unwrap();
    sb.cmd()
        .args(["rotate", "nas"])
        .assert()
        .success()
        .stdout(predicate::str::contains("nas: Login successful").and(predicate::str::contains("works everywhere")));
    assert!(sb.ssh_g("nas").contains("/nas_ed25519\n"), "the old key stays in use until the switch");
    sb.cmd().args(["rotate", "nas", "--finish"]).assert().success();
    assert!(sb.path(".ssh/archive/nas_ed25519").exists());
    // Without the old line on the server only the new key can be the one that logs in.
    let new_only: String = fs::read_to_string(&authorized)
        .unwrap()
        .lines()
        .filter(|l| *l != nas_pub.trim())
        .map(|l| format!("{l}\n"))
        .collect();
    fs::write(&authorized, new_only).unwrap();
    sb.cmd().args(["test", "nas"]).assert().success();
}

/// A server only reachable through another one: ssh-keyscan cannot get there, so the host key comes
/// through the jump host – and is still confirmed before anything connects.
#[test]
#[cfg(unix)]
fn a_server_behind_a_jump_host() {
    use common::{sshd_path, start_sshd, user};
    if !has_tools() {
        return;
    }
    let Some(sshd) = sshd_path() else { return };
    let sb = Sandbox::new();
    sb.ssh_shim();
    sb.real_keyscan();
    let me = user();
    let start = |name: &str| {
        let dir = sb.dir.path().join(name);
        fs::create_dir_all(&dir).unwrap();
        let authorized = dir.join("authorized_keys");
        fs::write(&authorized, "").unwrap();
        (start_sshd(&sshd, &dir, &authorized), authorized)
    };
    let ((_bastion, bastion_port), bastion_keys) = start("bastion");
    let ((_inner, inner_port), inner_keys) = start("inner");
    let add = |name: &str, host: &str, port: u16, extra: &[&str]| {
        let port = port.to_string();
        let args =
            ["--provider", "generic", "--host", host, "--alias", name, "--user", &me, "--port", &port, "--no-browser"];
        sb.new_profile(name, &[&args[..], extra].concat());
    };
    add("bastion", "127.0.0.1", bastion_port, &[]);
    add("inner", "localhost", inner_port, &["--proxy-jump", "bastion"]);
    fs::write(&bastion_keys, sb.read(".ssh/bastion_ed25519.pub")).unwrap();
    fs::write(&inner_keys, sb.read(".ssh/inner_ed25519.pub")).unwrap();
    assert!(sb.ssh_g("inner").contains("\nproxyjump bastion\n"));

    sb.cmd().args(["trust", "bastion", "--yes"]).assert().success();
    sb.cmd().args(["test", "inner"]).assert().code(1).stderr(predicate::str::contains("keybund trust inner"));
    sb.cmd().args(["trust", "inner", "--yes"]).assert().success().stdout(predicate::str::contains("SHA256:"));
    let host_key = fs::read_to_string(sb.dir.path().join("inner/host_ed25519.pub")).unwrap();
    let blob = host_key.split_whitespace().nth(1).unwrap();
    assert_eq!(sb.read(".ssh/known_hosts.d/inner"), format!("[localhost]:{inner_port} ssh-ed25519 {blob}\n"));
    sb.cmd().args(["test", "inner"]).assert().success();

    sb.cmd().args(["edit", "inner", "--edit-host", "inner", "--proxy-jump", "x;y", "--yes"]).assert().failure();
    sb.cmd().args(["edit", "inner", "--edit-host", "inner", "--proxy-jump", "", "--yes"]).assert().success();
    assert!(!sb.read(".ssh/config.d/keybund.conf").contains("ProxyJump"));
}

/// A server `nas` that lets the key of the entry `nas` in, reached by its alias.
#[cfg(unix)]
fn nas(sb: &Sandbox, sshd: &std::path::Path) -> (common::Killed, std::path::PathBuf) {
    let dir = sb.dir.path().join("server");
    fs::create_dir_all(&dir).unwrap();
    let authorized = dir.join("authorized_keys");
    fs::write(&authorized, "").unwrap();
    let (server, port) = common::start_sshd(sshd, &dir, &authorized);
    let (me, port) = (common::user(), port.to_string());
    sb.new_profile(
        "nas",
        &["--provider", "generic", "--host", "127.0.0.1", "--alias", "nas", "--user", &me, "--port", &port],
    );
    fs::write(&authorized, sb.read(".ssh/nas_ed25519.pub")).unwrap();
    (server, authorized)
}

/// The host key belongs to the entry, not to the new key: asked for under the entry's name and
/// stored where its `Host` block looks.
#[test]
#[cfg(unix)]
fn replacing_a_key_asks_for_the_host_key_of_the_entry() {
    if !has_tools() {
        return;
    }
    let Some(sshd) = common::sshd_path() else { return };
    let sb = Sandbox::new();
    sb.ssh_shim();
    sb.real_keyscan();
    let _server = nas(&sb, &sshd);
    sb.cmd()
        .args(["rotate", "nas"])
        .assert()
        .code(1)
        .stdout(predicate::str::contains("New key created"))
        .stderr(predicate::str::contains("keybund trust nas --host nas").and(predicate::str::contains("+next").not()));
}

/// An ssh-agent of the sandbox's own.
#[cfg(unix)]
fn agent(sb: &Sandbox) -> (common::Killed, std::path::PathBuf) {
    let sock = sb.dir.path().join("agent");
    let child = std::process::Command::new("ssh-agent").arg("-D").arg("-a").arg(&sock).stdout(Stdio::null()).spawn();
    let killed = common::Killed(child.unwrap());
    for _ in 0..250 {
        if sock.exists() {
            break;
        }
        std::thread::sleep(std::time::Duration::from_millis(20));
    }
    (killed, sock)
}

/// ssh offers the keys in the agent first, and there the old one usually is (`AddKeysToAgent`).
#[test]
#[cfg(unix)]
fn a_new_key_is_tested_while_the_agent_holds_the_old_one() {
    if !has_tools() {
        return;
    }
    let Some(sshd) = common::sshd_path() else { return };
    let sb = Sandbox::new();
    sb.ssh_shim();
    sb.real_keyscan();
    let (_server, _) = nas(&sb, &sshd);
    let (_agent, sock) = agent(&sb);
    let cmd = |args: &[&str]| {
        let mut cmd = sb.cmd();
        cmd.env("SSH_AUTH_SOCK", &sock).args(args);
        cmd.assert()
    };
    let loaded = || {
        let out = std::process::Command::new("ssh-add").arg("-l").env("SSH_AUTH_SOCK", &sock).output().unwrap();
        String::from_utf8(out.stdout).unwrap()
    };
    cmd(&["trust", "nas", "--yes"]).success();
    cmd(&["test", "nas"]).success();
    assert_eq!(loaded().matches("SHA256:").count(), 1, "{}", loaded());

    cmd(&["rotate", "nas"]).success().stdout(predicate::str::contains("works everywhere"));
}

/// A test puts the new key into the agent (`AddKeysToAgent`); deleted, it must not keep logging in.
#[test]
#[cfg(unix)]
fn a_cancelled_replacement_leaves_the_agent_too() {
    if !has_tools() {
        return;
    }
    let sb = Sandbox::new();
    sb.new_profile("p", &["--provider", "github", "--host", "github.com", "--no-browser"]);
    let (_agent, sock) = agent(&sb);
    let mut config = keybund_core::store::load(&keybund_core::Env::with_home(&sb.home)).unwrap();
    keybund_core::rotate::start(&keybund_core::Env::with_home(&sb.home), &mut config, "p", None).unwrap();
    let next = config.profile("p").unwrap().next_key.clone().unwrap();
    let ssh_add = || {
        let mut cmd = std::process::Command::new("ssh-add");
        cmd.env("SSH_AUTH_SOCK", &sock);
        cmd
    };
    assert!(ssh_add().arg("-q").arg(sb.home.join(&next.path[2..])).status().unwrap().success());
    sb.cmd().env("SSH_AUTH_SOCK", &sock).args(["rotate", "p", "--cancel"]).assert().success();
    let left = String::from_utf8(ssh_add().arg("-l").output().unwrap().stdout).unwrap();
    assert!(!left.contains("SHA256:"), "still in the agent: {left}");
}

/// The jump host refuses: the server behind it never saw the key and does not need it added.
#[test]
#[cfg(unix)]
fn a_refusing_jump_host_is_not_blamed_on_the_server() {
    if !has_tools() {
        return;
    }
    let Some(sshd) = common::sshd_path() else { return };
    let sb = Sandbox::new();
    sb.ssh_shim();
    sb.real_keyscan();
    let (_server, authorized) = nas(&sb, &sshd);
    sb.cmd().args(["trust", "nas", "--yes"]).assert().success();
    sb.new_profile(
        "inner",
        &["--provider", "generic", "--host", "localhost", "--alias", "inner", "--proxy-jump", "nas", "--no-browser"],
    );
    fs::create_dir_all(sb.path(".ssh/known_hosts.d")).unwrap();
    let known = sb.read(".ssh/known_hosts.d/nas");
    let key = known.split_once(' ').unwrap().1;
    fs::write(sb.path(".ssh/known_hosts.d/inner"), format!("localhost {key}")).unwrap();
    fs::write(&authorized, "").unwrap();
    sb.cmd()
        .args(["test", "inner"])
        .assert()
        .code(1)
        .stderr(predicate::str::contains("inner: The jump host nas refused the login"))
        .stdout(predicate::str::contains("install-key inner").not());
}

/// The passphrase asked for the jump host says nothing about the key the server behind it refuses.
#[test]
#[cfg(unix)]
fn a_passphrase_for_the_jump_host_does_not_hide_a_refusal() {
    if !has_tools() {
        return;
    }
    let Some(sshd) = common::sshd_path() else { return };
    let sb = Sandbox::new();
    sb.ssh_shim();
    sb.real_keyscan();
    let (_server, _) = nas(&sb, &sshd);
    let change = ["-q", "-p", "-P", "", "-N", "secret", "-f"];
    let key = sb.path(".ssh/nas_ed25519");
    assert!(std::process::Command::new("ssh-keygen").args(change).arg(key).status().unwrap().success());
    let dir = sb.dir.path().join("inner");
    fs::create_dir_all(&dir).unwrap();
    let authorized = dir.join("authorized_keys");
    fs::write(&authorized, "").unwrap();
    let (_inner, port) = common::start_sshd(&sshd, &dir, &authorized);
    let port = port.to_string();
    let host = ["--provider", "generic", "--host", "localhost", "--alias", "inner", "--port", &port];
    sb.new_profile("inner", &[&host[..], &["--proxy-jump", "nas"]].concat());
    sb.script("askpass", "#!/bin/sh\necho secret\n");
    let cmd = |args: &[&str]| {
        let mut cmd = sb.cmd();
        cmd.env("SSH_ASKPASS", sb.bin.join("askpass")).env("SSH_ASKPASS_REQUIRE", "force").args(args);
        cmd.assert()
    };
    cmd(&["trust", "nas", "--yes"]).success();
    cmd(&["trust", "inner", "--yes"]).success();
    cmd(&["test", "inner"])
        .code(1)
        .stderr(predicate::str::contains("inner: The server does not know this key"))
        .stdout(predicate::str::contains("install-key inner"));
}

/// Everything that changes profiles.toml or moves key files waits for the app or another run.
#[test]
fn commands_that_write_wait_for_the_lock() {
    if !has_tools() {
        return;
    }
    let sb = Sandbox::new();
    for id in ["active", "old", "gone"] {
        sb.new_profile(id, &["--provider", "github", "--host", "github.com", "--no-browser"]);
    }
    for id in ["old", "gone"] {
        sb.cmd().args(["archive", id, "--yes"]).assert().success();
    }
    let before = sb.read(".config/keybund/profiles.toml");
    let lock = keybund_core::store::lock(&keybund_core::Env::with_home(&sb.home)).unwrap();
    let commands: [&[&str]; 4] =
        [&["restore", "old"], &["delete", "gone", "--yes"], &["rotate", "active"], &["passphrase", "active"]];
    let mut did_not_wait = Vec::new();
    for args in commands {
        let mut child = sb.spawnable().args(args).stdout(Stdio::null()).stderr(Stdio::null()).spawn().unwrap();
        std::thread::sleep(std::time::Duration::from_millis(700));
        if child.try_wait().unwrap().is_some() {
            did_not_wait.push(args[0]);
        }
        let _ = child.kill();
        let _ = child.wait();
    }
    assert!(did_not_wait.is_empty(), "did not wait: {did_not_wait:?}");
    assert_eq!(sb.read(".config/keybund/profiles.toml"), before);
    drop(lock);
    sb.cmd().args(["restore", "old"]).assert().success();
}

/// The app and the CLI, or a setup script and the user, writing at the same
/// time: every profile survives and every config is written (a file lock
/// serializes load → change → save → apply across processes).
#[test]
fn parallel_runs_do_not_lose_profiles() {
    if !has_tools() {
        return;
    }
    let sb = Sandbox::new();
    let children: Vec<_> = (0..6)
        .map(|n| {
            let name = format!("Kunde {n}");
            let mut cmd = sb.spawnable();
            cmd.args(["new", "--name", &name, "--provider", "github", "--host", "github.com", "--yes", "--no-browser"]);
            cmd.stdout(std::process::Stdio::null()).stderr(std::process::Stdio::piped()).spawn().unwrap()
        })
        .collect();
    for child in children {
        let out = child.wait_with_output().unwrap();
        assert!(out.status.success(), "{}", String::from_utf8_lossy(&out.stderr));
    }
    let profiles = sb.read(".config/keybund/profiles.toml");
    assert_eq!(profiles.matches("[[profile]]").count(), 6, "{profiles}");
    for n in 0..6 {
        assert!(sb.path(&format!(".config/keybund/git/kunde-{n}.gitconfig")).exists(), "kunde-{n}");
        assert!(sb.path(&format!(".ssh/kunde-{n}_ed25519")).exists(), "key {n}");
    }
    sb.cmd().args(["apply", "--dry-run"]).assert().success().stdout(predicate::str::contains("Configs are up to date"));
}
