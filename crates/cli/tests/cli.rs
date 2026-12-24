//! Integration tests: one command at a time against a temporary HOME.

mod common;

use std::fs;

use common::{has_tools, Sandbox};
use predicates::prelude::*;

#[test]
fn help_lists_all_commands() {
    let sb = Sandbox::new();
    let out = sb.cmd().arg("--help").assert().success();
    let text = String::from_utf8_lossy(&out.get_output().stdout).to_string();
    for c in ["list", "new", "copy", "test", "which", "clone", "apply", "doctor", "keys", "archive"] {
        assert!(text.contains(c), "missing {c}");
    }
}

#[test]
fn list_without_profiles() {
    let sb = Sandbox::new();
    sb.cmd().arg("list").assert().success().stdout(predicate::str::contains("No keys yet"));
}

#[test]
fn new_requires_flags_without_terminal() {
    let sb = Sandbox::new();
    sb.cmd().args(["new"]).assert().code(2).stderr(predicate::str::contains("--name is missing"));
}

#[test]
fn new_follows_the_global_git_identity() {
    if !has_tools() {
        return;
    }
    let sb = Sandbox::new();
    std::fs::write(sb.path(".gitconfig"), "[user]\n\tname = Tristan\n\temail = t@privat.de\n").unwrap();
    // Same as ~/.gitconfig: nothing stored, the key follows it.
    sb.new_profile("Privat", &["--provider", "github", "--folder", "~/dev/privat"]);
    assert!(!sb.read(".config/keybund/profiles.toml").contains("[profile.git]"));
    assert!(!sb.read(".config/keybund/git/privat.gitconfig").contains("[user]"));
    // Another e-mail for a customer: only that is different.
    sb.new_profile("Kunde", &["--provider", "github", "--folder", "~/dev/kunde", "--git-email", "t@kunde.de"]);
    let kunde = sb.read(".config/keybund/git/kunde.gitconfig");
    assert!(kunde.contains("name = Tristan") && kunde.contains("email = t@kunde.de"), "{kunde}");
    sb.cmd()
        .args(["show", "privat"])
        .assert()
        .success()
        .stdout(predicate::str::contains("t@privat.de (from ~/.gitconfig)"));
    sb.cmd()
        .args(["edit", "kunde", "--sign", "--git-email", ""])
        .assert()
        .failure()
        .stderr(predicate::str::contains("is to sign commits but has no e-mail of its own"));
}

#[test]
fn new_generates_key_and_writes_configs() {
    if !has_tools() {
        return;
    }
    let sb = Sandbox::new();
    sb.new_profile(
        "Kunde C",
        &["--provider", "github", "--folder", "~/dev/kunde-c", "--git-name", "T", "--git-email", "t@c.de"],
    );

    assert!(sb.path(".ssh/kunde-c_ed25519").exists());
    assert!(sb.path(".ssh/kunde-c_ed25519.pub").exists());
    assert!(sb.path("dev/kunde-c").is_dir());
    let toml = sb.read(".config/keybund/profiles.toml");
    assert!(toml.contains("id = \"kunde-c\""));
    assert!(!toml.contains("default_profile"), "the standard key is only set on request");
    sb.cmd().args(["default", "kunde-c"]).assert().success();
    assert!(sb.read(".config/keybund/profiles.toml").contains("default_profile = \"kunde-c\""));
    assert!(sb.read(".config/keybund/git/index.gitconfig").contains("# Default key: "), "written right away");
    sb.cmd().args(["default", "--unset"]).assert().success();
    assert!(!sb.read(".config/keybund/profiles.toml").contains("default_profile"));
    assert!(!sb.read(".config/keybund/git/index.gitconfig").contains("Default key"));
    assert!(sb.read(".ssh/config").starts_with("Include ~/.ssh/config.d/keybund.conf"));
    assert!(sb
        .read(".config/keybund/git/index.gitconfig")
        .contains(&format!("[includeIf \"{}\"]", common::gitdir("~/dev/kunde-c/"))));
    assert!(sb.read(".config/keybund/git/kunde-c.gitconfig").contains("email = t@c.de"));
}

#[test]
fn new_rejects_duplicate_and_nested_folders() {
    if !has_tools() {
        return;
    }
    let sb = Sandbox::new();
    let args = ["--provider", "github", "--folder", "~/dev/a", "--git-name", "T", "--git-email", "t@a.de"];
    sb.new_profile("A", &args);
    sb.cmd()
        .args(["new", "--name", "A", "--yes"])
        .args(args)
        .assert()
        .failure()
        .stderr(predicate::str::contains("There is already a key"));
    sb.cmd()
        .args([
            "new",
            "--name",
            "B",
            "--yes",
            "--provider",
            "github",
            "--folder",
            "~/dev/a/sub",
            "--git-name",
            "T",
            "--git-email",
            "t@b.de",
        ])
        .assert()
        .failure()
        .stderr(predicate::str::contains("Git folders overlap"));
    assert!(!sb.path("dev/a/sub").exists(), "nothing created for a rejected folder");
    assert!(!sb.path(".ssh/b_ed25519").exists(), "no key for a rejected entry");
}

#[test]
fn new_with_existing_key() {
    if !has_tools() {
        return;
    }
    let sb = Sandbox::new();
    std::fs::create_dir_all(sb.path(".ssh")).unwrap();
    std::process::Command::new("ssh-keygen")
        .args(["-q", "-t", "ed25519", "-N", "", "-C", "old", "-f"])
        .arg(sb.path(".ssh/id_ed25519"))
        .status()
        .unwrap();
    sb.new_profile(
        "Server",
        &[
            "--provider",
            "generic",
            "--host",
            "1.2.3.4",
            "--alias",
            "meinserver",
            "--user",
            "t",
            "--key",
            "~/.ssh/id_ed25519",
        ],
    );
    let conf = sb.read(".ssh/config.d/keybund.conf");
    assert!(conf.contains("Host meinserver"));
    assert!(conf.contains("IdentityFile ~/.ssh/id_ed25519"));
    assert!(!sb.path(".ssh/server_ed25519").exists());
}

#[test]
fn copy_print_outputs_public_key() {
    if !has_tools() {
        return;
    }
    let sb = Sandbox::new();
    sb.new_profile(
        "P",
        &[
            "--provider",
            "github",
            "--folder",
            "~/dev/p",
            "--git-name",
            "T",
            "--git-email",
            "t@p.de",
            "--comment",
            "me@test",
        ],
    );
    sb.cmd()
        .args(["copy", "p", "--print"])
        .assert()
        .success()
        .stdout(predicate::str::starts_with("ssh-ed25519 ").and(predicate::str::contains("me@test")));
    // No clipboard in the sandbox: clear error instead of a hang.
    sb.cmd().args(["copy", "p"]).assert().code(2).stderr(predicate::str::contains("--print"));
}

#[test]
fn unknown_profile_is_a_clear_error() {
    let sb = Sandbox::new();
    sb.cmd().args(["show", "nope"]).assert().code(2).stderr(predicate::str::contains("There is no key “nope”"));
}

#[test]
fn apply_dry_run_writes_nothing() {
    if !has_tools() {
        return;
    }
    let sb = Sandbox::new();
    sb.new_profile(
        "P",
        &["--provider", "github", "--folder", "~/dev/p", "--git-name", "T", "--git-email", "t@p.de", "--no-apply"],
    );
    assert!(!sb.path(".ssh/config").exists());
    sb.cmd()
        .args(["apply", "--dry-run"])
        .assert()
        .success()
        .stdout(predicate::str::contains("+Include ~/.ssh/config.d/keybund.conf"));
    assert!(!sb.path(".ssh/config").exists());
    sb.cmd().args(["apply", "--yes"]).assert().success().stdout(predicate::str::contains("written"));
    sb.cmd().args(["apply", "--dry-run"]).assert().success().stdout(predicate::str::contains("Configs are up to date"));
}

#[test]
fn test_command_uses_exit_code_from_output() {
    if !has_tools() || cfg!(not(unix)) {
        return;
    }
    let sb = Sandbox::new();
    sb.new_profile("P", &["--provider", "github", "--folder", "~/dev/p", "--git-name", "T", "--git-email", "t@p.de"]);

    #[cfg(unix)]
    {
        // GitHub exits with 1 on success.
        sb.fake_ssh("Hi octocat! You have successfully authenticated, but GitHub does not provide shell access.", 1);
        sb.cmd().args(["test", "p"]).assert().success().stdout(predicate::str::contains("Connected as @octocat"));
        // The result is remembered for `show` and the app.
        sb.cmd().args(["show", "p"]).assert().success().stdout(predicate::str::contains("Last test"));
        // Stored as a message key, so the app shows it in its own language.
        let stored = sb.read(".config/keybund/last-tests.json");
        assert!(stored.contains("probe_connected") && stored.contains("@octocat"), "{stored}");
        sb.cmd().args(["show", "p"]).assert().success().stdout(predicate::str::contains("Connected as @octocat"));
        let log = sb.ssh_log();
        assert!(log.contains("IdentitiesOnly=yes"));
        assert!(log.contains("AddKeysToAgent=yes"));
        assert!(!log.contains("BatchMode"));
        assert!(log.contains("StrictHostKeyChecking=yes"));
        assert!(log.contains("git@github.com"));

        sb.fake_ssh("git@github.com: Permission denied (publickey).", 255);
        sb.cmd().args(["test", "p"]).assert().code(1).stderr(predicate::str::contains("GitHub does not know this key"));
    }
}

#[test]
fn default_and_keys() {
    if !has_tools() {
        return;
    }
    let sb = Sandbox::new();
    let common = ["--provider", "github", "--git-name", "T"];
    sb.new_profile("A", &[&common[..], &["--folder", "~/dev/a", "--git-email", "a@x.de"]].concat());
    sb.new_profile("B", &[&common[..], &["--folder", "~/dev/b", "--git-email", "b@x.de"]].concat());
    sb.cmd().args(["default", "b"]).assert().success();
    assert!(sb.read(".config/keybund/profiles.toml").contains("default_profile = \"b\""));
    sb.cmd()
        .arg("keys")
        .assert()
        .success()
        .stdout(predicate::str::contains("~/.ssh/a_ed25519").and(predicate::str::contains("[b]")));
    sb.cmd().arg("list").assert().success().stdout(predicate::str::contains("B (b) default"));
}

#[test]
fn show_prints_details_and_public_key() {
    if !has_tools() {
        return;
    }
    let sb = Sandbox::new();
    sb.new_profile(
        "P",
        &[
            "--provider",
            "gitlab",
            "--host",
            "gitlab.kunde.de",
            "--folder",
            "~/dev/p",
            "--git-name",
            "T",
            "--git-email",
            "t@p.de",
            "--sign",
        ],
    );
    sb.cmd().args(["show", "p"]).assert().success().stdout(
        predicate::str::contains("ssh-ed25519")
            .and(predicate::str::contains("SHA256:"))
            .and(predicate::str::contains("Git name       T\n"))
            .and(predicate::str::contains("Git e-mail     t@p.de"))
            .and(predicate::str::contains("Signing        yes"))
            .and(predicate::str::contains("gitlab.kunde.de (GitLab)")),
    );
}

#[test]
fn which_host_uses_ssh_g() {
    if !has_tools() || cfg!(not(unix)) {
        return;
    }
    let sb = Sandbox::new();
    sb.new_profile("Server", &["--provider", "generic", "--host", "1.2.3.4", "--alias", "meinserver", "--user", "t"]);
    #[cfg(unix)]
    {
        let key = sb.path(".ssh/server_ed25519");
        sb.fake_ssh_g(&format!(
            "hostname 1.2.3.4\nuser t\nport 22\nidentitiesonly yes\nidentityfile ~/.ssh/id_rsa\nidentityfile {}",
            key.display()
        ));
        sb.cmd().args(["which", "meinserver"]).assert().success().stdout(
            predicate::str::contains("~/.ssh/server_ed25519")
                .and(predicate::str::contains("Name           Server"))
                .and(predicate::str::contains("t@1.2.3.4:22"))
                .and(predicate::str::contains("keybund.conf · via Host meinserver"))
                .and(predicate::str::contains("yes, only this key is offered")),
        );

        // Unknown host: ssh tries several default keys.
        std::fs::write(sb.path(".ssh/id_rsa"), "x").unwrap();
        std::fs::write(sb.path(".ssh/id_ecdsa"), "x").unwrap();
        sb.fake_ssh_g(&format!(
            "hostname example.org\nport 22\nidentitiesonly no\nidentityfile {}\nidentityfile {}",
            sb.path(".ssh/id_rsa").display(),
            sb.path(".ssh/id_ecdsa").display()
        ));
        sb.cmd().args(["which", "example.org"]).assert().success().stdout(
            predicate::str::contains("ssh tries 2 keys one after the other")
                .and(predicate::str::contains("~/.ssh/id_rsa")),
        );
    }
}

#[test]
fn test_generic_server_and_missing_host() {
    if !has_tools() || cfg!(not(unix)) {
        return;
    }
    let sb = Sandbox::new();
    sb.new_profile("Server", &["--provider", "generic", "--host", "1.2.3.4", "--alias", "srv"]);
    #[cfg(unix)]
    {
        sb.fake_ssh("", 0);
        sb.cmd().args(["test", "server"]).assert().success().stdout(predicate::str::contains("srv: Login successful"));
        assert!(sb.ssh_log().contains("srv true"));
        sb.cmd()
            .args(["test", "server", "--host", "1.2.3.4"])
            .assert()
            .success()
            .stdout(predicate::str::contains("srv: Login successful"));
        sb.cmd()
            .args(["test", "server", "--host", "nas"])
            .assert()
            .code(2)
            .stderr(predicate::str::contains("Key “server” has no host nas"));
    }
}

#[test]
fn clone_errors_are_explained() {
    if !has_tools() {
        return;
    }
    let sb = Sandbox::new();
    sb.new_profile("P", &["--provider", "github", "--folder", "~/dev/p", "--git-name", "T", "--git-email", "t@p.de"]);
    sb.cmd()
        .args(["clone", "git@codeberg.org:a/b.git"])
        .assert()
        .code(2)
        .stderr(predicate::str::contains("No key has the host codeberg.org"));
    sb.cmd().args(["clone", "kaputt"]).assert().code(2).stderr(predicate::str::contains("Invalid repository URL"));
    std::fs::create_dir_all(sb.path("dev/p/b")).unwrap();
    sb.cmd()
        .args(["clone", "git@github.com:a/b.git"])
        .assert()
        .code(2)
        .stderr(predicate::str::contains("Target folder already exists: ~/dev/p/b"));
}

#[test]
fn keys_and_list_without_data() {
    let sb = Sandbox::new();
    sb.cmd().arg("keys").assert().success().stdout(predicate::str::contains("No keys found"));
    sb.cmd()
        .args(["doctor"])
        .assert()
        .code(1)
        .stdout(predicate::str::contains("The Include is missing in ~/.ssh/config"));
}

#[test]
fn invalid_id_and_existing_key_errors() {
    if !has_tools() {
        return;
    }
    let sb = Sandbox::new();
    let args = ["--provider", "github", "--folder", "~/dev/x", "--git-name", "T", "--git-email", "t@x.de"];
    sb.cmd()
        .args(["new", "--name", "!!!", "--yes"])
        .args(args)
        .assert()
        .code(2)
        .stderr(predicate::str::contains("Invalid key ID"));
    sb.cmd()
        .args(["new", "--name", "X", "--key", "~/.ssh/missing", "--yes"])
        .args(args)
        .assert()
        .code(2)
        .stderr(predicate::str::contains("Key missing"));
    std::fs::create_dir_all(sb.path(".ssh")).unwrap();
    std::fs::write(sb.path(".ssh/x_ed25519"), "x").unwrap();
    sb.cmd()
        .args(["new", "--name", "X", "--yes"])
        .args(args)
        .assert()
        .code(2)
        .stderr(predicate::str::contains("Key already exists"));
}

#[test]
fn without_terminal_nothing_is_removed_or_archived_without_yes() {
    if !has_tools() {
        return;
    }
    let sb = Sandbox::new();
    std::fs::create_dir_all(sb.path(".ssh")).unwrap();
    std::process::Command::new("ssh-keygen")
        .args(["-q", "-t", "ed25519", "-N", "", "-f"])
        .arg(sb.path(".ssh/work_ed25519"))
        .status()
        .unwrap();
    std::fs::write(sb.path(".ssh/config"), "Host work\n    HostName 10.0.0.1\n    IdentityFile ~/.ssh/work_ed25519\n")
        .unwrap();
    sb.cmd().args(["import", "--all", "--keep-old", "--yes"]).assert().success();
    // A later plain import must not delete the user's block.
    sb.cmd().arg("import").assert().success().stdout(predicate::str::contains("Without a terminal only with --yes"));
    assert!(sb.read(".ssh/config").contains("Host work"));
    sb.cmd()
        .args(["archive", "work"])
        .assert()
        .failure()
        .stderr(predicate::str::contains("Without a terminal only with --yes"));
    assert!(sb.path(".ssh/work_ed25519").exists());
}

#[test]
fn import_takes_over_an_existing_ssh_config() {
    if !has_tools() {
        return;
    }
    let sb = Sandbox::new();
    std::fs::create_dir_all(sb.path(".ssh/nebenjob")).unwrap();
    for key in [".ssh/privat_ed25519", ".ssh/nebenjob/id_ed25519"] {
        std::process::Command::new("ssh-keygen")
            .args(["-q", "-t", "ed25519", "-N", "", "-f"])
            .arg(sb.path(key))
            .status()
            .unwrap();
    }
    std::fs::write(
        sb.path(".ssh/config"),
        "# Privater Account\nHost github.com\n    User git\n    IdentityFile ~/.ssh/privat_ed25519\n\n# Nebenjob Account\nHost nebenjob\n    HostName github.com\n    IdentityFile ~/.ssh/nebenjob/id_ed25519\n",
    )
    .unwrap();

    // Without --all it only lists.
    sb.cmd().arg("import").assert().success().stdout(
        predicate::str::contains("Privater Account (privat) default")
            .and(predicate::str::contains("nebenjob → github.com"))
            .and(predicate::str::contains("keybund import --all")),
    );
    assert!(!sb.path(".config/keybund/profiles.toml").exists());

    sb.cmd().args(["import", "--all", "--yes"]).assert().success().stdout(
        predicate::str::contains("2 key(s) taken over: privat, nebenjob")
            .and(predicate::str::contains("Remove the entries that were taken over from ~/.ssh/config"))
            .and(
                predicate::str::contains("-IdentityFile ~/.ssh/privat_ed25519")
                    .or(predicate::str::contains("-    IdentityFile ~/.ssh/privat_ed25519")),
            ),
    );
    assert_eq!(sb.read(".ssh/config"), "Include ~/.ssh/config.d/keybund.conf\n");
    assert!(sb.read(".ssh/config.keybund-backup").contains("Privater Account"));
    assert!(sb.read(".ssh/config.d/keybund.conf").contains("Host nebenjob"));
    sb.cmd().arg("list").assert().success().stdout(predicate::str::contains("Privater Account (privat) default"));
    sb.cmd().arg("import").assert().success().stdout(predicate::str::contains("Nothing to take over"));
}

#[test]
fn uninstall_and_reinstall() {
    if !has_tools() {
        return;
    }
    let sb = Sandbox::new();
    std::fs::create_dir_all(sb.path(".ssh")).unwrap();
    std::fs::write(sb.path(".ssh/config"), "Host nas\n    User admin\n").unwrap();
    sb.new_profile("P", &["--provider", "github", "--folder", "~/dev/p", "--git-name", "T", "--git-email", "t@p.de"]);
    assert!(sb.read(".ssh/config").starts_with("Include"));

    sb.cmd().arg("uninstall").assert().code(2).stderr(predicate::str::contains("--yes"));
    sb.cmd().args(["uninstall", "--yes"]).assert().success().stdout(
        predicate::str::contains("-Include ~/.ssh/config.d/keybund.conf")
            .and(predicate::str::contains("Keybund removed")),
    );
    assert_eq!(sb.read(".ssh/config"), "Host nas\n    User admin\n");
    assert!(!sb.path(".ssh/config.d/keybund.conf").exists());
    assert!(sb.path(".ssh/p_ed25519").exists());
    sb.cmd().args(["uninstall", "--yes"]).assert().success().stdout(predicate::str::contains("Nothing to remove"));

    // The profiles survived: apply sets everything up again.
    sb.cmd().args(["apply", "--yes"]).assert().success();
    assert!(sb.read(".ssh/config").starts_with("Include"));
}

#[test]
fn edit_changes_folders_hosts_identity_and_key() {
    if !has_tools() {
        return;
    }
    let sb = Sandbox::new();
    sb.new_profile(
        "Kunde",
        &["--provider", "github", "--folder", "~/dev/kunde", "--git-name", "T", "--git-email", "t@k.de"],
    );

    // Without options: shows the profile.
    sb.cmd().args(["edit", "kunde"]).assert().success().stdout(predicate::str::contains("Nothing changed"));

    sb.cmd()
        .args([
            "edit",
            "kunde",
            "--add-folder",
            "~/work/kunde",
            "--remove-folder",
            "~/dev/kunde",
            "--git-email",
            "neu@k.de",
            "--sign",
            "--name",
            "Kunde GmbH",
            "--yes",
        ])
        .assert()
        .success()
        .stdout(predicate::str::contains("+ Folder ~/work/kunde/").and(predicate::str::contains("written")));
    let toml = sb.read(".config/keybund/profiles.toml");
    assert!(toml.contains("name = \"Kunde GmbH\""));
    assert!(toml.contains("\"~/work/kunde/\"") && !toml.contains("~/dev/kunde/"));
    let index = sb.read(".config/keybund/git/index.gitconfig");
    assert!(index.contains(&common::gitdir("~/work/kunde/")) && !index.contains("~/dev/kunde/"));
    let gitconfig = sb.read(".config/keybund/git/kunde.gitconfig");
    assert!(gitconfig.contains("email = neu@k.de") && gitconfig.contains("gpgsign = true"));

    // Server host with alias, then remove it again.
    sb.cmd()
        .args(["edit", "kunde", "--add-host", "10.0.0.5", "--alias", "kundenserver", "--user", "admin", "--yes"])
        .assert()
        .success();
    assert!(sb
        .read(".ssh/config.d/keybund.conf")
        .contains("Host kundenserver 10.0.0.5\n    HostName 10.0.0.5\n    User admin"));
    // Change it: what is not given stays, an empty value removes it.
    sb.cmd()
        .args(["edit", "kunde", "--edit-host", "kundenserver", "--hostname", "10.0.0.6", "--port", "2200", "--yes"])
        .assert()
        .success();
    assert!(sb
        .read(".ssh/config.d/keybund.conf")
        .contains("Host kundenserver 10.0.0.6\n    HostName 10.0.0.6\n    User admin\n    Port 2200"));
    sb.cmd().args(["edit", "kunde", "--edit-host", "10.0.0.6", "--user", "", "--yes"]).assert().success();
    let conf = sb.read(".ssh/config.d/keybund.conf");
    assert!(conf.contains("Host kundenserver 10.0.0.6") && !conf.contains("User admin"));
    sb.cmd()
        .args(["edit", "kunde", "--edit-host", "nope", "--user", "x"])
        .assert()
        .code(2)
        .stderr(predicate::str::contains("has no host nope"));
    // github.com twice: which one is meant has to be said.
    sb.cmd().args(["edit", "kunde", "--add-host", "github.com", "--alias", "gh-a", "--yes"]).assert().success();
    sb.cmd().args(["edit", "kunde", "--edit-host", "github.com", "--alias", "gh-b", "--yes"]).assert().success();
    sb.cmd()
        .args(["edit", "kunde", "--edit-host", "github.com", "--alias", "gh-c"])
        .assert()
        .code(2)
        .stderr(predicate::str::contains("more than one"));
    sb.cmd().args(["edit", "kunde", "--edit-host", "gh-b", "--alias", "", "--yes"]).assert().success();
    sb.cmd().args(["edit", "kunde", "--remove-host", "gh-a", "--yes"]).assert().success();
    sb.cmd().args(["edit", "kunde", "--hostname", "x"]).assert().code(2);
    sb.cmd().args(["edit", "kunde", "--remove-host", "kundenserver", "--yes"]).assert().success();
    assert!(!sb.read(".ssh/config.d/keybund.conf").contains("kundenserver"));

    // Errors are explained, nothing is saved.
    sb.cmd()
        .args(["edit", "kunde", "--remove-folder", "~/nope"])
        .assert()
        .code(2)
        .stderr(predicate::str::contains("does not have the folder ~/nope"));
    sb.cmd().args(["edit", "kunde", "--alias", "x"]).assert().code(2).stderr(predicate::str::contains("--add-host"));
    sb.cmd()
        .args(["edit", "kunde", "--key", "~/.ssh/missing"])
        .assert()
        .code(2)
        .stderr(predicate::str::contains("Key missing"));
    sb.new_profile(
        "Andere",
        &["--provider", "github", "--folder", "~/dev/andere", "--git-name", "T", "--git-email", "t@a.de"],
    );
    sb.cmd()
        .args(["edit", "andere", "--add-folder", "~/work/kunde/sub", "--yes"])
        .assert()
        .code(2)
        .stderr(predicate::str::contains("Git folders overlap"));

    // Switch to an existing key.
    sb.cmd().args(["edit", "andere", "--key", "~/.ssh/kunde_ed25519", "--yes"]).assert().success();
    assert!(sb.read(".config/keybund/git/andere.gitconfig").contains("ssh -i ~/.ssh/kunde_ed25519"));
}

#[test]
fn install_key_runs_ssh_with_the_key_on_stdin() {
    if !has_tools() || cfg!(not(unix)) {
        return;
    }
    let sb = Sandbox::new();
    sb.new_profile("NAS", &["--provider", "generic", "--host", "192.168.1.5", "--alias", "nas", "--user", "admin"]);
    #[cfg(unix)]
    {
        // Fake ssh: records its arguments and stdin, answers like the remote script.
        let log = sb.dir.path().join("install.log");
        common::write_executable(
            &sb.bin.join("ssh"),
            &format!("#!/bin/sh\necho \"$@\" > '{0}'\ncat >> '{0}'\necho KEYBUND_ADDED\n", log.display()),
        );

        sb.cmd().args(["install-key", "nas"]).assert().success().stdout(predicate::str::contains("Key added on nas"));
        let logged = std::fs::read_to_string(&log).unwrap();
        assert!(logged.contains("IdentitiesOnly=no"));
        assert!(logged.contains("admin@192.168.1.5"));
        assert!(logged.contains(sb.read(".ssh/nas_ed25519.pub").trim()), "public key goes over stdin");

        sb.cmd()
            .args(["install-key", "nas", "--host", "other"])
            .assert()
            .code(2)
            .stderr(predicate::str::contains("has no host other"));
    }
}

#[test]
fn install_key_opens_the_page_for_git_hosts() {
    if !has_tools() || cfg!(not(unix)) {
        return;
    }
    let sb = Sandbox::new();
    sb.new_profile(
        "Firma",
        &[
            "--provider",
            "gitlab",
            "--host",
            "gitlab.firma.de",
            "--folder",
            "~/dev/f",
            "--git-name",
            "T",
            "--git-email",
            "t@f.de",
            "--comment",
            "t@f",
        ],
    );
    #[cfg(unix)]
    {
        let opened = sb.fake_xdg_open();
        // Without a desktop there is no clipboard: the pubkey is printed instead.
        sb.cmd()
            .args(["install-key", "firma"])
            .assert()
            .success()
            .stdout(predicate::str::contains("ssh-ed25519 "))
            .stdout(predicate::str::contains(
                "Paste it at GitLab as a new SSH key: https://gitlab.firma.de/-/user_settings/ssh_keys",
            ))
            .stdout(predicate::str::contains("keybund test firma --host gitlab.firma.de"));
        assert_eq!(std::fs::read_to_string(opened).unwrap().trim(), "https://gitlab.firma.de/-/user_settings/ssh_keys");
    }
}

#[test]
fn config_changes_the_defaults_for_new_profiles() {
    if !has_tools() {
        return;
    }
    let sb = Sandbox::new();
    sb.cmd()
        .args(["config"])
        .assert()
        .success()
        .stdout(predicate::str::contains("projects-dir").and(predicate::str::contains("~/dev")));
    sb.cmd().args(["config", "projects-dir", "~/work/"]).assert().success();
    sb.cmd().args(["config", "keys-dir", "~/.ssh/keybund"]).assert().success();
    sb.cmd()
        .args(["config", "known-hosts-per-profile", "nein"])
        .assert()
        .success()
        .stdout(predicate::str::contains("keybund apply"));
    sb.cmd()
        .args(["config", "projects-dir", "relativ"])
        .assert()
        .code(2)
        .stderr(predicate::str::contains("Invalid folder"));
    sb.cmd()
        .args(["config", "absolute-ssh-include", "vielleicht"])
        .assert()
        .code(2)
        .stderr(predicate::str::contains("not a yes/no value"));
    sb.cmd().args(["config", "farbe", "x"]).assert().code(2).stderr(predicate::str::contains("Unknown setting"));
    sb.cmd().args(["config", "keys-dir"]).assert().code(2).stderr(predicate::str::contains("Value missing"));
    let toml = sb.read(".config/keybund/profiles.toml");
    assert!(toml.contains("projects_dir = \"~/work\""), "{toml}");
    assert!(toml.contains("known_hosts_per_profile = false"), "{toml}");

    sb.new_profile(
        "Kunde X",
        &["--provider", "github", "--git-name", "T", "--git-email", "t@x.de", "--folder", "~/work/kunde-x"],
    );
    assert!(sb.path(".ssh/keybund/kunde-x_ed25519").exists());
}

#[test]
fn unknown_host_keys_are_confirmed_first() {
    if !has_tools() || cfg!(not(unix)) {
        return;
    }
    let sb = Sandbox::new();
    sb.new_profile("Server", &["--provider", "generic", "--host", "10.1.2.3", "--alias", "srv", "--port", "2222"]);
    #[cfg(unix)]
    {
        sb.fake_ssh("", 0);
        sb.fake_keyscan(
            "[10.1.2.3]:2222 ssh-ed25519 AAAAC3NzaC1lZDI1NTE5AAAAIOMqqnkVzrm0SdG6UOoqKLsabgH5C9okWi0dh2l9GKJl",
        );
        sb.cmd()
            .args(["test", "server"])
            .assert()
            .code(1)
            .stdout(predicate::str::contains("First connection to [10.1.2.3]:2222"))
            .stdout(predicate::str::contains("SHA256:+DiY3wvvV6TuJJhbpZisF/zLDA0zPMSvHdkr4UvCOqU"))
            .stderr(predicate::str::contains("keybund trust server --host srv"));
        assert!(!sb.ssh_log().contains(" true"), "no connection before the key is confirmed");

        sb.cmd()
            .args(["trust", "server", "--yes"])
            .assert()
            .success()
            .stdout(predicate::str::contains("saved in ~/.ssh/known_hosts.d/server"));
        assert!(sb.read(".ssh/known_hosts.d/server").starts_with("[10.1.2.3]:2222 ssh-ed25519 AAAA"));
        sb.cmd().args(["trust", "server"]).assert().success().stdout(predicate::str::contains("host key is known"));
        sb.cmd().args(["test", "server"]).assert().success();
        assert!(sb.ssh_log().contains("StrictHostKeyChecking=yes"));

        // The Host block keeps new keys of this server in the profile's file.
        assert!(sb
            .read(".ssh/config.d/keybund.conf")
            .contains("UserKnownHostsFile ~/.ssh/known_hosts.d/server ~/.ssh/known_hosts"));

        // Archiving takes the file along.
        sb.cmd().args(["archive", "server", "--yes"]).assert().success();
        assert!(!sb.path(".ssh/known_hosts.d/server").exists());
        assert!(sb.path(".ssh/archive/known_hosts-server").exists());
    }
}

/// A script or a pipe cannot answer a question: without --yes nothing of the
/// user's files is written, as the documentation promises.
#[test]
fn without_a_terminal_the_users_files_need_yes() {
    if !has_tools() {
        return;
    }
    let sb = Sandbox::new();
    sb.cmd()
        .args(["new", "--name", "Foo", "--provider", "github", "--host", "github.com", "--no-browser"])
        .assert()
        .success()
        .stdout(predicate::str::contains("Without a terminal only with --yes"));
    assert!(sb.path(".ssh/foo_ed25519").exists(), "the key and the profile are created");
    assert!(sb.read(".config/keybund/profiles.toml").contains("id = \"foo\""));
    assert!(!sb.read(".ssh/config").contains("keybund"), "but nothing of the user's files is touched");
    assert!(!sb.path(".gitconfig").exists());
    sb.cmd().args(["edit", "foo", "--add-folder", "~/dev/foo"]).assert().success();
    assert!(!sb.path(".gitconfig").exists());
    sb.cmd().args(["apply", "--yes"]).assert().success();
    assert!(sb.read(".ssh/config").starts_with("Include ~/.ssh/config.d/keybund.conf\n"));
}

/// A refused key leaves nothing behind – no folder, no profile.
#[test]
fn a_refused_key_creates_no_folders() {
    if !has_tools() {
        return;
    }
    let sb = Sandbox::new();
    fs::create_dir_all(sb.path(".ssh")).unwrap();
    fs::write(sb.path(".ssh/foo_ed25519"), "not really a key").unwrap();
    sb.cmd()
        .args([
            "new",
            "--name",
            "Foo",
            "--provider",
            "github",
            "--host",
            "github.com",
            "--folder",
            "~/dev/foo",
            "--yes",
            "--no-browser",
        ])
        .assert()
        .code(2)
        .stderr(predicate::str::contains("already exists"));
    assert!(!sb.path("dev/foo").exists());
    assert!(!sb.path(".config/keybund/profiles.toml").exists());
}

/// `import --all` takes what it can: a block whose key file is gone is
/// skipped with a word, the others become keys.
#[test]
fn import_all_skips_blocks_without_a_key_file() {
    if !has_tools() {
        return;
    }
    let sb = Sandbox::new();
    fs::create_dir_all(sb.path(".ssh")).unwrap();
    assert!(std::process::Command::new("ssh-keygen")
        .args(["-q", "-t", "ed25519", "-N", "", "-f"])
        .arg(sb.path(".ssh/work_ed25519"))
        .status()
        .unwrap()
        .success());
    fs::write(
        sb.path(".ssh/config"),
        "Host work\n    HostName gitlab.example.com\n    User git\n    IdentityFile ~/.ssh/work_ed25519\n\nHost old\n    HostName old.example.com\n    IdentityFile ~/.ssh/gone_ed25519\n",
    )
    .unwrap();
    sb.cmd()
        .args(["import", "--all", "--yes", "--keep-old"])
        .assert()
        .success()
        .stdout(predicate::str::contains("skipped").and(predicate::str::contains("gone_ed25519")))
        .stdout(predicate::str::contains("1 key(s) taken over"));
    assert!(sb.read(".config/keybund/profiles.toml").contains("work_ed25519"));
}

/// Every tested host keeps its own result, also with `--host`, and `show`
/// lists them – the same file the app reads for each host's row.
#[test]
#[cfg(unix)]
fn the_last_test_is_kept_per_host() {
    if !has_tools() {
        return;
    }
    let sb = Sandbox::new();
    sb.new_profile("Server", &["--provider", "generic", "--host", "1.2.3.4", "--alias", "srv"]);
    sb.cmd().args(["edit", "server", "--add-host", "5.6.7.8", "--alias", "backup", "--yes"]).assert().success();
    sb.fake_ssh("", 0);
    sb.cmd().args(["test", "server", "--host", "srv"]).assert().success();
    sb.fake_ssh("root@5.6.7.8: Permission denied (publickey).", 255);
    sb.cmd().args(["test", "server", "--host", "backup"]).assert().code(1);
    let stored = sb.read(".config/keybund/last-tests.json");
    assert!(stored.contains("\"server/srv\"") && stored.contains("\"server/backup\""), "{stored}");
    sb.cmd().args(["show", "server"]).assert().success().stdout(
        predicate::str::contains("srv: Login successful")
            .and(predicate::str::contains("backup: The server does not know this key")),
    );
}

/// A Git folder that cannot be created: nothing is saved, the key stays as
/// it was, and the message names the folder.
#[test]
fn edit_saves_nothing_when_a_folder_cannot_be_created() {
    if !has_tools() {
        return;
    }
    let sb = Sandbox::new();
    sb.new_profile("Foo", &["--provider", "github", "--host", "github.com", "--no-browser"]);
    let before = sb.read(".config/keybund/profiles.toml");
    fs::write(sb.path("afile"), "not a directory").unwrap();
    sb.cmd()
        .args(["edit", "foo", "--add-folder", "~/afile/dev", "--yes"])
        .assert()
        .code(2)
        .stderr(predicate::str::contains("Cannot create the folder ~/afile/dev"));
    assert_eq!(sb.read(".config/keybund/profiles.toml"), before);
}

/// sshd 9.8+ blocks an address that keeps connecting without logging in,
/// and ssh-keyscan opens one connection per key type. Keybund asks for the
/// Ed25519 key alone first (one connection), for the others only when the
/// server has none, and not again when the host does not answer at all.
#[test]
#[cfg(unix)]
fn host_keys_are_scanned_with_as_few_connections_as_possible() {
    if !has_tools() {
        return;
    }
    let sb = Sandbox::new();
    sb.new_profile("Server", &["--provider", "generic", "--host", "10.1.2.3", "--alias", "srv"]);
    let log = sb.path("keyscan.log");
    // A server without an Ed25519 key: a banner on stderr every round, a key only in the second.
    let fake = |keys: &str| format!("#!/bin/sh\necho \"$*\" >> '{}'\n{keys}\n", log.display());
    // A key only the second round brings (the pinned GitHub ECDSA key will do).
    let ecdsa = "ecdsa-sha2-nistp256 AAAAE2VjZHNhLXNoYTItbmlzdHAyNTYAAAAIbmlzdHAyNTYAAABBBEmKSENjQEezOmxkZMy7opKgwFB9nkt5YRrYMjNuG5N87uRgg6CLrbo5wAdT/y6v0mKV0U2w0WZ2YB/++Tpockg=";
    sb.script(
        "ssh-keyscan",
        &fake(&format!(
            "echo '# 10.1.2.3:22 SSH-2.0-OpenSSH_9.9' >&2\ncase \"$*\" in *rsa*) echo '10.1.2.3 {ecdsa}';; esac"
        )),
    );
    sb.cmd().args(["trust", "server"]).assert().stdout(predicate::str::contains("First connection to 10.1.2.3"));
    let calls = sb.read("keyscan.log");
    let rounds: Vec<&str> = calls.lines().collect();
    assert_eq!(rounds.len(), 2, "{calls}");
    assert!(rounds[0].contains("-t ed25519 "), "{calls}");
    assert!(rounds[1].contains("-t ecdsa,rsa "), "{calls}");

    // An Ed25519 key answers in the first round: one connection.
    fs::remove_file(&log).unwrap();
    sb.script(
        "ssh-keyscan",
        &fake("echo '10.1.2.3 ssh-ed25519 AAAAC3NzaC1lZDI1NTE5AAAAIOMqqnkVzrm0SdG6UOoqKLsabgH5C9okWi0dh2l9GKJl'"),
    );
    let _ = sb.cmd().args(["trust", "server"]).assert();
    assert_eq!(sb.read("keyscan.log").lines().count(), 1);

    // No answer at all: not asked a second time.
    fs::remove_file(&log).unwrap();
    sb.script("ssh-keyscan", &fake("true"));
    let _ = sb.cmd().args(["trust", "server"]).assert();
    assert_eq!(sb.read("keyscan.log").lines().count(), 1);
}

/// `export` on one computer, `import` on another: the same configs come out,
/// also while the key files are still to be copied.
#[test]
fn settings_move_to_another_computer() {
    if !has_tools() {
        return;
    }
    let old = Sandbox::new();
    old.new_profile("NAS", &["--provider", "generic", "--host", "10.0.0.5", "--alias", "nas", "--user", "admin"]);
    let file = old.home.join("keybund.toml");
    let path = file.to_str().unwrap();
    old.cmd().args(["export", path]).assert().success().stdout(predicate::str::contains("SSH keys are not included"));
    old.cmd().args(["export", path]).assert().code(2).stderr(predicate::str::contains("--force"));
    old.cmd().args(["export", path, "--force"]).assert().success();
    let text = std::fs::read_to_string(&file).unwrap();
    old.cmd().arg("export").assert().success().stdout(text.clone());
    assert!(text.contains("keybund_export = 1") && !text.contains("PRIVATE KEY"));

    let new = Sandbox::new();
    // Without a terminal only on request.
    new.cmd().args(["import", path]).assert().success().stdout(predicate::str::contains("--yes"));
    assert!(!new.home.join(".config/keybund/profiles.toml").exists());
    new.cmd()
        .args(["import", path, "--yes"])
        .assert()
        .success()
        .stdout(predicate::str::contains("imported: nas").and(predicate::str::contains("~/.ssh/nas_ed25519")));
    assert_eq!(new.read(".ssh/config.d/keybund.conf"), old.read(".ssh/config.d/keybund.conf"));
    new.cmd()
        .args(["import", path, "--yes"])
        .assert()
        .success()
        .stdout(predicate::str::contains("Everything is here already"));

    // Changed here in the meantime: stays, unless --replace is given.
    new.cmd().args(["edit", "nas", "--edit-host", "nas", "--hostname", "10.0.0.6", "--yes"]).assert().success();
    new.cmd().args(["import", path, "--yes"]).assert().success();
    assert!(new.read(".ssh/config.d/keybund.conf").contains("10.0.0.6"));
    new.cmd().args(["import", path, "--yes", "--replace"]).assert().success();
    assert!(new.read(".ssh/config.d/keybund.conf").contains("HostName 10.0.0.5"));
}

#[test]
fn skill_is_printed_and_installed() {
    let sb = Sandbox::new();
    let printed = sb.cmd().arg("skill").assert().success().get_output().stdout.clone();
    let printed = String::from_utf8(printed).unwrap();
    assert!(printed.starts_with("---\nname: keybund\ndescription: "), "{printed}");
    assert!(!sb.path(".claude").exists(), "printing installs nothing");

    let file = ".claude/skills/keybund/SKILL.md";
    sb.cmd().args(["skill", "install"]).assert().success().stdout(predicate::str::contains(format!("~/{file}")));
    assert_eq!(sb.read(file), printed);
    sb.cmd().args(["skill", "install"]).assert().success().stdout(predicate::str::contains("skill is up to date"));
    assert!(!sb.path(".claude/skills/keybund/SKILL.md.keybund-backup").exists());

    // An older or changed version is replaced, but not lost.
    fs::write(sb.path(file), "mine").unwrap();
    sb.cmd().args(["skill", "install"]).assert().success();
    assert_eq!(sb.read(file), printed);
    assert_eq!(sb.read(".claude/skills/keybund/SKILL.md.keybund-backup"), "mine");

    sb.cmd().args(["skill", "install", "--dir"]).arg(sb.path("agent/skills")).assert().success();
    assert_eq!(sb.read("agent/skills/keybund/SKILL.md"), printed);
    sb.cmd().args(["skill", "install"]).env("CLAUDE_CONFIG_DIR", sb.path("claude")).assert().success();
    assert_eq!(sb.read("claude/skills/keybund/SKILL.md"), printed);
}

/// The skill relies on this: without a terminal the fingerprint is shown,
/// but only `--yes` accepts it.
#[test]
fn trust_shows_the_fingerprint_without_a_terminal() {
    if !has_tools() {
        return;
    }
    let sb = Sandbox::new();
    sb.new_profile("NAS", &["--provider", "generic", "--host", "192.0.2.1", "--alias", "nas"]);
    let public = sb.read(".ssh/nas_ed25519.pub");
    let key: Vec<&str> = public.split_whitespace().take(2).collect();
    sb.fake_keyscan(&format!("192.0.2.1 {}", key.join(" ")));
    sb.cmd()
        .args(["trust", "nas"])
        .assert()
        .code(2)
        .stdout(predicate::str::contains("SHA256:"))
        .stderr(predicate::str::contains("is not confirmed"));
    assert!(!sb.path(".ssh/known_hosts.d/nas").exists());
}

#[test]
fn remotes_switches_https_repositories_to_ssh() {
    if !has_tools() {
        return;
    }
    let sb = Sandbox::new();
    sb.new_profile("P", &["--host", "git.example.org", "--provider", "gitlab", "--folder", "~/dev/p"]);
    let repo = sb.path("dev/p/app");
    std::fs::create_dir_all(&repo).unwrap();
    sb.git(&repo, &["init", "-q"]);
    sb.git(&repo, &["remote", "add", "origin", "https://git.example.org/t/app.git"]);

    // Listing changes nothing.
    sb.cmd().args(["remotes", "p"]).assert().success().stdout(
        predicate::str::contains("https://git.example.org/t/app.git → git@git.example.org:t/app.git")
            .and(predicate::str::contains("--yes")),
    );
    assert_eq!(sb.git(&repo, &["config", "remote.origin.url"]), "https://git.example.org/t/app.git");
    sb.cmd().args(["remotes", "--yes"]).assert().success().stdout(predicate::str::contains("1 remote(s) switched"));
    assert_eq!(sb.git(&repo, &["config", "remote.origin.url"]), "git@git.example.org:t/app.git");
    sb.cmd().arg("remotes").assert().success().stdout(predicate::str::contains("No HTTPS remotes"));
}

#[test]
fn an_archived_key_is_restored_or_deleted() {
    if !has_tools() {
        return;
    }
    let sb = Sandbox::new();
    sb.new_profile("P", &["--host", "10.0.0.7", "--provider", "generic", "--alias", "nas"]);
    sb.cmd().args(["delete", "p", "--yes"]).assert().failure().stderr(predicate::str::contains("not archived"));
    sb.cmd().args(["archive", "p", "--yes"]).assert().success();
    assert!(!sb.read(".ssh/config.d/keybund.conf").contains("nas"));
    sb.cmd().args(["restore", "p"]).assert().success().stdout(predicate::str::contains("active again"));
    assert!(sb.read(".ssh/config.d/keybund.conf").contains("Host nas"));

    sb.cmd().args(["archive", "p", "--yes"]).assert().success();
    sb.cmd().args(["delete", "p"]).assert().failure().stderr(predicate::str::contains("--yes"));
    assert!(sb.path(".ssh/archive/p_ed25519").exists());
    sb.cmd().args(["delete", "p", "--yes"]).assert().success();
    assert!(!sb.path(".ssh/archive/p_ed25519").exists());
}

#[test]
fn a_key_that_is_not_added_yet_is_not_switched_silently() {
    if !has_tools() {
        return;
    }
    let sb = Sandbox::new();
    sb.new_profile("P", &["--host", "github.com", "--provider", "github"]);
    sb.fake_ssh("git@github.com: Permission denied (publickey).", 255);
    sb.cmd()
        .args(["rotate", "p"])
        .assert()
        .code(1)
        .stdout(predicate::str::contains("ssh-ed25519 ").and(predicate::str::contains("settings/ssh/new")));
    sb.cmd().args(["rotate", "p", "--finish"]).assert().failure().stderr(predicate::str::contains("--yes"));
    assert!(sb.path(".ssh/p_ed25519").exists());
    sb.cmd().args(["rotate", "p", "--cancel"]).assert().success();
    assert!(!sb.read(".config/keybund/profiles.toml").contains("next_key"));
    assert!(sb.path(".ssh/p_ed25519").exists());
}

#[test]
fn test_all_covers_every_key() {
    if !has_tools() {
        return;
    }
    let sb = Sandbox::new();
    sb.new_profile("A", &["--host", "github.com", "--provider", "github"]);
    sb.new_profile("B", &["--host", "gitlab.com", "--provider", "gitlab"]);
    sb.fake_ssh("Hi tristan! You've successfully authenticated", 1);
    // The fake answers like GitHub: GitLab's greeting is another one, so that test fails.
    sb.cmd()
        .args(["test", "--all"])
        .assert()
        .code(1)
        .stdout(predicate::str::contains("github.com: Connected as @tristan"))
        .stderr(predicate::str::contains("gitlab.com:"));
    // Forgetting the key is no silent "all".
    sb.cmd().arg("test").assert().code(2);
}

#[test]
fn a_passphrase_is_only_changed_on_a_terminal() {
    if !has_tools() {
        return;
    }
    let sb = Sandbox::new();
    sb.new_profile("A", &[]);
    sb.cmd().args(["passphrase", "a"]).assert().failure().stderr(predicate::str::contains("terminal"));
    sb.cmd().args(["passphrase", "b"]).assert().failure();
}
