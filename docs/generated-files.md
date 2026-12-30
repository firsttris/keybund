---
description: "Every file Keybund writes, with examples: the SSH config, the Git includes, allowed signers, known hosts and backups."
---

# What Keybund writes

Keybund writes standard OpenSSH and Git configuration, and ssh and Git do the rest. Nothing runs in the
background: close or remove Keybund and everything keeps working.

A key in Keybund is an SSH key pair (created with `ssh-keygen`, Ed25519, or taken over from `~/.ssh`)
plus where it is used:

- a **Git folder** becomes an `includeIf "gitdir:…"` rule with the key's `core.sshCommand` and, if you
  set them, its name and e-mail for commits;
- a **server** becomes a `Host` block that matches its alias and hostname or IP;
- a **Git account** (GitHub, GitLab, Bitbucket) is reached through such a folder or an alias such as
  `git@github-client:…`;
- an optional **default key** is used by Git everywhere else.

The tab **Generated config** of each key shows its part of these files. What really applies you can
check in [Which key?](app.md#which-key), the connection test and the
[doctor](troubleshooting.md#doctor-checks).

## Overview

| File | Owner | Content | Read by |
|---|---|---|---|
| `~/.ssh/config` | **you** | one line added at the very top: `Include ~/.ssh/config.d/keybund.conf` | ssh |
| `~/.ssh/config.d/keybund.conf` | Keybund | a `Host` block per server and per aliased Git account | ssh, through the include |
| `~/.gitconfig` | **you** | one `[include]` added as the last entry | Git |
| `~/.config/keybund/git/index.gitconfig` | Keybund | the default key and one `includeIf "gitdir:…"` per Git folder | Git, through the include |
| `~/.config/keybund/git/<id>.gitconfig` | Keybund | per key: identity, `core.sshCommand`, signing | Git, through `includeIf` |
| `~/.config/keybund/allowed_signers` | Keybund | e-mail and public key of each signing key | Git, when verifying signatures |
| `~/.ssh/known_hosts.d/<id>` | Keybund and ssh | host keys of a key's servers | ssh, through `UserKnownHostsFile` |

Keybund's files start with `# Managed by Keybund – manual changes will be overwritten.` In your two
files it only adds or moves its one include, after a [backup](#backups).

```mermaid
flowchart TB
  P["~/.config/keybund/profiles.toml<br/>your keys and where they apply"]
  subgraph you["Your files"]
    SC["~/.ssh/config"]
    GC["~/.gitconfig"]
  end
  subgraph kb["Keybund's files"]
    KC["~/.ssh/config.d/keybund.conf<br/>Host nas 192.168.1.20 …"]
    IDX["git/index.gitconfig<br/>[core] sshCommand (default key)<br/>[includeIf gitdir:~/dev/acme/]"]
    P1["git/acme.gitconfig<br/>user.email, core.sshCommand"]
    P2["git/privat.gitconfig<br/>user, sshCommand, signing"]
    AS["allowed_signers"]
  end
  P -- "rendered" --> kb
  SC -- "Include (line 1)" --> KC
  GC -- "[include] (last)" --> IDX
  IDX -- "gitdir:~/dev/acme/" --> P1
  IDX -- "gitdir:~/dev/privat/" --> P2
  P2 -. "gpg.ssh.allowedSignersFile" .-> AS
```

## SSH: `~/.ssh/config.d/keybund.conf`

```sshconfig
# Managed by Keybund – manual changes will be overwritten.
# Included from the top of ~/.ssh/config.

# Key: Privat
Host meinserver 1.2.3.4
    HostName 1.2.3.4
    User tristan
    Port 22
    IdentityFile ~/.ssh/privat_ed25519
    IdentitiesOnly yes
    AddKeysToAgent yes
    UserKnownHostsFile ~/.ssh/known_hosts.d/privat ~/.ssh/known_hosts
    UpdateHostKeys yes

# Key: Kunde B
Host github-kunde-b
    HostName github.com
    User git
    IdentityFile ~/.ssh/kunde-b_ed25519
    IdentitiesOnly yes
    AddKeysToAgent yes

Host *
```

Why each line is there:

- **`Host meinserver 1.2.3.4`** – a server matches by alias *and* by hostname/IP. A Git account gets a
  block only with an alias: a block for plain `github.com` would add its key to every connection to
  GitHub. Behind a jump host it gets a block with only the `ProxyJump`.
- **`User git`** for Git providers – otherwise `ssh -T github-kunde-b` would log in with your local
  user name.
- **`IdentitiesOnly yes`** – ssh offers only the keys in `IdentityFile` lines, not every key in the
  agent. That prevents “Too many authentication failures” (low `MaxAuthTries`) and logins with the
  wrong GitHub account.
- **`AddKeysToAgent yes`** – after you typed a passphrase once, the agent keeps the key.
- **`UserKnownHostsFile`** (servers, when known_hosts per key is on) – new host keys go to the key's
  own file, known ones in `~/.ssh/known_hosts` still count. **`UpdateHostKeys yes`** keeps that file
  current when a server rotates its keys (ssh does this only for the default file otherwise).
- **`IgnoreUnknown UseKeychain` + `UseKeychain yes`** (macOS only, also in `core.sshCommand`) –
  Apple's ssh keeps the passphrase in the Keychain, so no prompt after a restart. `IgnoreUnknown`
  comes first because OpenSSH from Homebrew or MacPorts does not know `UseKeychain` and would refuse
  the whole file.
- **`Host *`** at the end – ssh stays in the last `Host` section, so without it the lines after the
  `Include` in your `~/.ssh/config` would apply only to Keybund's last host.

> [!WARNING]
> `IdentitiesOnly` does not stop an `IdentityFile` your own `~/.ssh/config` applies to all hosts
> (under `Host *`, a `Match` or outside any block): it is offered too. The doctor warns about those.

### The include line in `~/.ssh/config`

```sshconfig
Include ~/.ssh/config.d/keybund.conf

# … your own configuration, unchanged …
```

OpenSSH uses the **first** value it finds, and an `Include` inside a `Host` block applies only to that
host. So Keybund's include must be the first directive of the file: then it wins over a later
`Host *` with another `IdentityFile` and applies everywhere. Keybund puts it there, moves it back if
something got above it, and the doctor checks it.

With **Include with the full path** (`absolute_ssh_include`) the line uses the full path, which libssh
before 0.10.2 (Dolphin/KIO on older distributions) needs because it does not expand `~`.

## Git: `index.gitconfig` and one file per key

```ini title="~/.config/keybund/git/index.gitconfig"
# Managed by Keybund – manual changes will be overwritten.
# Included from ~/.gitconfig.

# Default key: Privat
[core]
	sshCommand = ssh -i ~/.ssh/privat_ed25519 -o IdentitiesOnly=yes -o AddKeysToAgent=yes

[includeIf "gitdir:~/dev/privat/"]
	path = ~/.config/keybund/git/privat.gitconfig

[includeIf "gitdir:~/dev/acme/"]
	path = ~/.config/keybund/git/acme.gitconfig
```

```ini title="~/.config/keybund/git/acme.gitconfig"
# Managed by Keybund – manual changes will be overwritten.
# Key: Acme
[user]
	email = tristan@acme.example
[core]
	sshCommand = ssh -i ~/.ssh/acme_ed25519 -o IdentitiesOnly=yes -o AddKeysToAgent=yes
```

- **`core.sshCommand`** is how Git chooses the key, independent of the remote URL. The default key's
  `sshCommand` comes first in `index.gitconfig`; a folder's include comes later and overrides it (in Git, the last
  value wins).
- **`includeIf "gitdir:~/dev/acme/"`** – the trailing `/` makes the rule match every repository below
  the folder.
- **`[user]`** only contains what you set; an empty name or e-mail leaves the value from
  `~/.gitconfig`.
- Values that need it are quoted (`"…"`).

<details>
<summary>Symlinks, worktrees, macOS</summary>

- Without the trailing `/`, Git would compare the pattern with the repository's `.git` directory
  itself and match only a bare repository at that path.
- Keybund stores folders with symlinks resolved and without `.` or `..`, because Git compares the real
  path of the `.git` directory – a repository entered through a symlink still matches.
- For linked worktrees Git uses the main repository's `.git` directory: a worktree outside the folder
  still belongs to the key of its main repository, and a worktree *inside* the folder whose main
  repository lies outside gets no key from the folder.
- On macOS the rule reads `gitdir/i:` – the file system ignores case by default, so `~/Dev/acme`
  matches too.

</details>

### The include in `~/.gitconfig`

```ini
[user]
	name = Tristan
	email = tristan@example.org

# Added by Keybund
[include]
	path = ~/.config/keybund/git/index.gitconfig
```

In Git the **last** value wins, so Keybund's include must be the **last** entry: a `[core] sshCommand`
or `[user] email` added below it, for example by `git config --global user.email …`, would override the
folder rules. Keybund moves it back to the end whenever it writes, and the doctor reports when it is
not last. Your settings above it apply wherever no Keybund rule does.

### Commit signing

For a key with **Sign commits**, its gitconfig additionally gets:

```ini
[user]
	signingkey = ~/.ssh/privat_ed25519.pub
[gpg]
	format = ssh
[commit]
	gpgsign = true
[gpg "ssh"]
	allowedSignersFile = ~/.config/keybund/allowed_signers
```

and `~/.config/keybund/allowed_signers` lists the signing keys, one per line:

```text
tristan@example.org namespaces="git" ssh-ed25519 AAAAC3NzaC1lZDI1NTE5AAAA…
```

`allowedSignersFile` is set only in the key's own gitconfig, so an allowed-signers file of your own
still applies elsewhere. Tags are not signed automatically (`tag.gpgSign` would turn every lightweight
tag into an annotated one); use `git tag -s`.

## How writing works

The app writes at once, the CLI after a confirmation:

1. **Render.** Every file Keybund owns, and `~/.ssh/config` and `~/.gitconfig` with the include, are
   computed from `profiles.toml`.
2. **Plan.** The result is compared with the disk; `keybund apply --dry-run` shows the diffs.
3. **Write.** A file changed since the plan was made is never overwritten. Writes are atomic
   (temporary file, `fsync`, rename) and go through symlinks, for example of a dotfiles manager. Files
   below `~/.ssh` get mode `600` (ssh refuses a group-writable config), the Git files `644`;
   `~/.gitconfig` keeps its permissions.
4. **Remove.** Files no longer needed (an archived key's gitconfig, `allowed_signers` when no key
   signs) are deleted.

## Backups

Before Keybund changes `~/.ssh/config` or `~/.gitconfig`, it copies the file to
`~/.ssh/config.keybund-backup` or `~/.gitconfig.keybund-backup`:

- while Keybund's include is **not yet** in the file, every write refreshes the backup;
- once it is in, the backup is kept as it is;
- if the file did not exist before Keybund, a stale backup is removed: “restore” then removes the file.

`keybund uninstall --restore-backups` (or the option in **Remove Keybund**) puts these backups back.
Removing taken-over blocks after an import uses the same backup.

## What Keybund never touches

- **Private keys.** Keybund knows paths, fingerprints and public keys. Keys are created by
  `ssh-keygen`; archiving moves the files, uninstalling leaves them alone.
- **Your settings** in `~/.ssh/config` and `~/.gitconfig` – only the one include line each.
- **Repositories.** `.git/config` is changed only when you switch remotes to SSH (**Switch to SSH** or
  `keybund remotes`); the clone helper passes the key with `git -c` for that one command.
- **`~/.ssh/known_hosts`** – except for the pinned keys of GitHub, GitLab.com and Bitbucket, appended
  when you first test against them, and server host keys you confirmed while known_hosts per key is
  off. If your config sets `UserKnownHostsFile`, they go to the first file named there (`ssh -G` says
  which), because ssh reads that one.
