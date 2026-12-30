---
description: "What each Keybund doctor check means, typical SSH and Git errors such as Permission denied (publickey), and how to fix them."
---

# Troubleshooting

Start with these two:

- **Doctor** (app) or `keybund doctor`: checks everything Keybund depends on. **Fix** or
  `keybund doctor --fix` repairs what is safe to repair.
- **Which key?** for one folder or host: type it into the sidebar's search, or run
  `keybund which <folder|host>`.

## Doctor checks

| Check | What it means | Fix |
|---|---|---|
| **N keys loaded** / **profiles.toml is invalid** / **Configs cannot be computed** | `profiles.toml` cannot be read or breaks a [validation rule](configuration.md#validation). | Correct the value the message names. |
| **ssh is not installed** (or ssh-keygen, git) | `ssh`, `ssh-keygen` or `git` is missing. | Install OpenSSH client / Git. |
| **~/.ssh has permissions … instead of 700** | Group or others can write `~/.ssh` and could swap keys or the config. | `--fix`: `chmod 700 ~/.ssh` |
| **Private keys with too open permissions** | Others can read a private key; ssh refuses it (`0400` is fine). | `--fix`: `chmod 600` |
| **ssh does not read this config** | `~/.ssh/config` or `keybund.conf` belongs to someone else (edited with `sudo`) or is writable by group or others. ssh says “Bad owner or permissions”, and no `Host` block applies. | `--fix` clears the write bits; a wrong owner needs `chown`. |
| **Key files are missing** | A key file was moved or deleted. | Restore it, or `keybund edit <key> --key <path>`. |
| **The Include is not at the top** | Keybund's `Include` is not first in `~/.ssh/config`: it may apply to one `Host` block only, and earlier values win. | `--fix` moves it up. |
| **The Include is missing in ~/.ssh/config** (or ~/.gitconfig) | The file was replaced or restored without it. | `--fix` writes it again. |
| **Keybund is no longer at the end of ~/.gitconfig** | Something after the include (e.g. from `git config --global`) may override the folder rules. | `keybund apply` moves it back. |
| **N file(s) not up to date** | A generated file was edited or deleted by hand. | `--fix` or `keybund apply` |
| **GIT_SSH_COMMAND overrides Keybund** | `GIT_SSH_COMMAND` or `GIT_CONFIG_GLOBAL` is set (process, login shell or shell config file); Git then ignores Keybund's rules. | Remove the line the doctor names, open a new terminal or log in again. |
| **No ssh-agent reachable** | A key with a passphrase asks on every connection. | Enable your desktop's agent (KDE: ksshaskpass + `ssh-agent`, GNOME: gcr-ssh-agent). |
| **ssh-agent only runs in the terminal** | Your shell profile starts an agent that Keybund, Dolphin and the IDE do not see. | Use the desktop's agent (above) and drop that line. |
| **AddKeysToAgent missing** | The agent would not remember the key. | `keybund apply` |
| **Old entry for github.com in ~/.ssh/config** | Your own block still offers a key that Keybund covers: the wrong key can log in. | `--fix` removes it (with a backup). |
| **Global / Duplicate entry for … in ~/.ssh/config** | Your own `Host` block mixes in another key, or duplicates one of Keybund's. | **Take over existing SSH config**, then remove it. |
| **IdentityFile for all hosts in ~/.ssh/config** | An `IdentityFile` under `Host *`, a `Match` or outside any block is offered to *every* host. | Move it into a `Host` block, or take it over as a key. |
| **The default key replaces your core.sshCommand** | You set `core.sshCommand` in `~/.gitconfig`, and the default key overrides it. | Remove yours, or `keybund default --unset`. |
| **The key of “…” is N years old** | Older than two years. | **Replace key …** or `keybund rotate <KEY>` |
| **Git folders do not exist** | Not there (yet). | Create the folder, or remove it from the key. |
| **Dolphin does not see Keybund's config** | Dolphin's libssh before 0.10.2 ignores `~` in `Include`. | `--fix` (**Include with the full path**) |

## Typical problems

### `git push` says “Permission denied (publickey)”

1. `keybund which` in the repository. No key? It is outside every Git folder and there is no default
   key: add the folder to the right key.
2. **Test** on the key's Git account (or `keybund test <key>`). “GitHub does not know this key”:
   **Add key** and paste it into the right account.
3. Doctor: is `GIT_SSH_COMMAND` set? It overrides everything.

### `git push` works, but with the wrong account

GitHub says `ERROR: Permission to org/repo.git denied to other-user`: it recognised another key.

- The repository is outside the key's folders, or your own `~/.ssh/config` offers another key: remove
  the **old** or **global entry** the doctor reports.
- The repository has its own `core.sshCommand` (“which key?” notes it;
  `git config --local core.sshCommand` shows it): `git config --local --unset core.sshCommand`.
- The test shows “Logged in, but with … instead of this key”: the same key file is registered in two
  GitHub accounts, or the agent offers another key first (`IdentitiesOnly` in everything Keybund
  writes prevents that).

### Commits have the wrong e-mail

`git config --show-origin user.email` shows the source. If it is not Keybund's `<key>.gitconfig`:

- the repository is outside the key's folders;
- the key has no e-mail (then `~/.gitconfig` applies);
- something after Keybund's include in `~/.gitconfig` overrides it (the doctor reports that);
- the repository has its own `user.email`, which always wins.

### “Too many authentication failures”

Every block Keybund writes has `IdentitiesOnly yes`, so Keybund does not cover this host: add it as a
server, or check `keybund which <host>`.

### “Host key verification failed” / the test says the host key changed

The server presents another host key than the stored one. If you know why (reinstalled, new IP),
remove the old entry and confirm the new fingerprint:

```sh
ssh-keygen -R <host> -f ~/.ssh/known_hosts.d/<key>   # or ~/.ssh/known_hosts
keybund trust <key> --host <host>
```

> [!WARNING]
> If you do not know why, do not connect – ask whoever runs the server.

### `git clone` uses the wrong key

Git takes the key of the folder it clones *into*. Outside the Git folders (e.g. `~/Downloads`) that is
the default key, and GitHub answers “Repository not found”. Clone inside the key's folder
(`cd ~/dev/client-a && git clone …`), or use **Clone repository** / `keybund clone <url>`.

### A passphrase is asked on every push

No agent is running, the key is not in it, or the agent only exists in your terminal (started from
`.bashrc`/`.zshrc`). The doctor shows **No ssh-agent reachable** or **ssh-agent only runs in the
terminal**. With an agent, `AddKeysToAgent yes` adds the key after the first use; **Loaded in the
agent** on the key page confirms it.

### The test says “Wrong passphrase”, “Passphrase prompt cancelled” or “Could not ask for the passphrase”

Never a server problem: ssh asks only after the server accepted the key.

- **Wrong passphrase**: refused up to three times.
- **Cancelled**: the dialog was closed; test again.
- **Could not ask**: no askpass program and no terminal. Install `ksshaskpass` (KDE) or
  `ssh-askpass`, or load the key once with `ssh-add` in a terminal.

### The test says “Login successful – but the server runs no commands”

The key was accepted; the account only runs a forced command (`command="…"` in `authorized_keys`,
`git-shell`, a backup user, Gitea's `git` user). That is a working login.

### The app cannot open the browser

It then shows the link to copy. It tries `flatpak-spawn --host xdg-open` from a toolbox or
distrobox, and `gio open` as a fallback.

### macOS: “Keybund” cannot be opened / is damaged

The app is not notarized by Apple yet. Open it once with **System Settings → Privacy & Security →
Open Anyway**, or remove the download mark: `xattr -dr com.apple.quarantine /Applications/Keybund.app`
(see [Installation](installation.md)).

### macOS: the passphrase is asked again after every restart

Only Apple's `/usr/bin/ssh` understands `UseKeychain yes`. If `which ssh` shows Homebrew's or
MacPorts' ssh, use Apple's, or run `ssh-add` once per session.

### macOS: the app asks for a passphrase in a dialog titled “Keybund”

That is Keybund's own dialog for a key's passphrase or a server's password (macOS brings none). With
`UseKeychain` the passphrase goes into the Keychain and is not asked again.

### Git asks for a user name and password

The remote is `https://…`: no SSH key takes part. Switch it on the key's page (one click), with
`keybund remotes <KEY>`, or by hand: `git remote set-url origin git@github.com:org/repo.git`.

### Dolphin: `sftp://nas` asks for a password or does not find the host

See the Dolphin check above. Dolphin also needs the host key in a known_hosts file it reads: test the
server once in Keybund to confirm it.

## Starting over

- `keybund apply` writes every generated file again from `profiles.toml`.
- `keybund uninstall --restore-backups` restores `~/.ssh/config` and `~/.gitconfig` from before
  Keybund and removes all generated files. `profiles.toml` stays, so `keybund apply` sets it up again.
- Still stuck? [Open an issue](https://github.com/firsttris/keybund/issues/new) with the output of
  `keybund doctor` and `keybund which` (paths and fingerprints, no private data).
