---
description: "What Keybund does with private keys, passphrases, host keys, known_hosts and file permissions, and why it never reads a private key."
---

# Security and host keys

What Keybund does with your keys, what it never does, and why.

## Private keys

- **Never read.** Keybund works with paths, fingerprints and public keys (`<key>.pub`). Login and
  signing are done by `ssh`, `ssh-keygen` or `git`.
- **Created by `ssh-keygen`** as Ed25519 (`ssh-keygen -t ed25519`), mode `600`.
- **Passphrases stay off the command line.** An askpass helper in a private folder (mode `700`, removed
  right after) reads it from an environment variable of that one process, so `ps` never shows it.
- **Keybund stores none.** With `AddKeysToAgent yes` you type it once per session and `ssh-agent` keeps
  the unlocked key in memory (on macOS `UseKeychain yes` also puts it into the Keychain); the doctor checks that an agent is reachable.
- **Archiving moves, never deletes.** Archived keys go to `~/.ssh/archive/` (mode `700`) with their
  public key and known_hosts file; uninstalling never touches keys. Only **Delete for good** on an
  archived key deletes it, after a confirmation.

## Only the right key is offered

Every block and `core.sshCommand` Keybund writes has `IdentitiesOnly yes`, so ssh offers exactly that
key. A client's server never learns which other keys you have, and GitHub cannot log you in as the
wrong account.

The connection test reads from `ssh -v` *which* key the server accepted and reports another one as a
failure (“Logged in, but with … instead of this key”). Password, keyboard-interactive, GSSAPI
(Kerberos) and host-based logins and shared connections (`ControlPath`) are switched off, so only the
key can make a test pass.

## Host keys

A host key proves you are talking to the real server. Keybund does not trust the first key it sees
(`StrictHostKeyChecking=accept-new`).

- **GitHub, GitLab.com and Bitbucket**: their published host keys (Ed25519 and ECDSA) are built in and
  written to `~/.ssh/known_hosts` without a question. If your `~/.ssh/config` sets
  `UserKnownHostsFile` (under `Host *`, say), they go to the first file named there; only the files
  `ssh -G` names count as "known".
- **Every other host**: before the first test, key upload or `keybund trust`, Keybund fetches the key
  with `ssh-keyscan` and shows its **SHA256 fingerprint**. Only after **Fingerprint matches** is it
  stored, and ssh connects with `StrictHostKeyChecking=yes`. Compare it with what the server shows
  locally (`ssh-keygen -lf /etc/ssh/ssh_host_ed25519_key.pub`) or your hoster's console.
- **A changed host key** is refused and the test says so. If the change is expected (a reinstalled
  server), remove the old entry (`ssh-keygen -R <host> -f ~/.ssh/known_hosts.d/<key>`) and confirm the
  new one.

<details>
<summary>Why only one key type is fetched</summary>

`ssh-keyscan` asks for the Ed25519 key, and for ECDSA/RSA only if there is none. Each key type costs a
connection, and OpenSSH 9.8+ blocks an address for a while after too many connections without a login
(`PerSourcePenalties`). ssh learns the other keys later through `UpdateHostKeys`.

</details>

### known_hosts per key

With **Server fingerprints per key** (on by default), a key's `Host` blocks read

```sshconfig
UserKnownHostsFile ~/.ssh/known_hosts.d/<key> ~/.ssh/known_hosts
UpdateHostKeys yes
```

New host keys go to the key's own file; keys in `~/.ssh/known_hosts` still count. When you archive the
key of a finished project, its servers' host keys leave with it (`~/.ssh/archive/known_hosts-<key>`).
`UpdateHostKeys yes` lets ssh learn rotated host keys for this file too (by default only for
`~/.ssh/known_hosts`).

## Values cannot inject configuration

Names, hosts, users, folders and key paths are validated before saving
([rules](configuration.md#validation)):

- no line breaks or control characters (they would add directives);
- no wildcards or spaces in host patterns (they would match other hosts);
- no glob characters in Git folders;
- no `%` or `${` in key paths (ssh would expand them);
- no leading `-` (it could be read as an option).

Git values are quoted where needed. Hostnames and URLs reach `ssh`, `ssh-keyscan` and `git clone`
after `--`, and the clone helper accepts only SSH, Git and HTTPS URLs (not `ext::` or local paths).

## Files and permissions

- Writes are atomic (temporary file, `fsync`, rename) and never overwrite a file changed since the plan.
- `~/.ssh/config` and Keybund's files below `~/.ssh` are kept at `600`; `profiles.toml` and Keybund's
  config folder at `600`/`700`.
- The doctor reports a group- or world-writable `~/.ssh` and private keys readable by others;
  `keybund doctor --fix` corrects them (`700` for `~/.ssh`, `600` for keys).
- Your `~/.ssh/config` and `~/.gitconfig` get a backup before the first change.
- A repository's `.git/config` is changed only when you press **Switch to SSH** on a key's page or
  confirm `keybund remotes`: Git (`git remote set-url`) then replaces the listed remotes' addresses.

## Network

Keybund makes no network connections of its own and has no telemetry. OpenSSH and Git connect only when
you trigger it: connection test, adding a key to a server (`ssh`), fetching host keys (`ssh-keyscan`),
cloning (`git`). “Add key” for GitHub, GitLab and Bitbucket opens a page in your browser – no token, no
login in Keybund.

One exception, **off by default**: **Settings → About Keybund → Tell me about new versions** asks GitHub
once a day for the public list of releases (`git ls-remote`, no login, no keys). Nothing is downloaded or
installed.

## Environment variables that switch Keybund off

- **`GIT_SSH_COMMAND`** overrides every `core.sshCommand`, so Git would ignore the folder rules.
- **`GIT_CONFIG_GLOBAL`** makes Git read another file instead of `~/.gitconfig`, so Keybund's include
  is never seen.

A desktop app does not inherit your shell profile, so Keybund also asks your login shell and searches
`~/.bashrc`, `~/.zshrc`, `~/.profile`, fish's `config.fish` and similar files; the doctor names the line.

## Reporting a vulnerability

Please do not report security problems in a public issue. Contact the author privately through
[teufel-it.de](https://teufel-it.de) instead.
