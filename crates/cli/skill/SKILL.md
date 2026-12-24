---
name: keybund
description: Manage SSH keys, server logins and Git identities with the keybund command line. Use for anything about SSH keys, ~/.ssh/config, "ssh to this server", a server's new address, several GitHub/GitLab/Bitbucket accounts on one computer, which key or e-mail a repository uses, "Permission denied (publickey)", commit signing with SSH, or moving that setup to another computer.
---

# Keybund

Keybund keeps a list of SSH keys and where each one is used (servers, Git accounts, Git folders) and
generates the OpenSSH and Git configuration from it. Afterwards plain `ssh`, `git`, `scp` and `rsync`
pick the right key.

`keybund --help` and `keybund <command> --help` list every option; look there instead of guessing.
`<KEY>` in the help is a key's ID as shown by `keybund list`.

If `keybund` is not found, tell the user: the command line is a download of its own
(<https://firsttris.github.io/keybund/installation.html#command-line>), the desktop app does not
contain it. Do not fall back to editing `~/.ssh/config` without asking.

## Rules

- Change servers, keys and Git folders through `keybund`. Never edit what it generates:
  `~/.ssh/config.d/keybund.conf` and `~/.config/keybund/git/`.
- Never read, print or copy a private key. Public keys (`keybund copy <KEY> --print`) are fine.
- Look before you change: `keybund list`, `keybund show <KEY>`. Prefer adding a host to a fitting key
  or taking an existing key over creating one, and ask when it is unclear which key is meant.
- Commands that write ask first, and you have no terminal to answer in: pass `--yes` for what the
  user asked for. `keybund apply --dry-run` shows pending changes without writing.
- Ask the user before `archive`, `delete`, `uninstall`, `import --replace`, `export --force` and `default`.
- Host keys: `test`, `trust` and `install-key` stop at a server that is not known yet and print its
  fingerprint. Show it to the user and run `keybund trust <KEY> --host <HOST> --yes` only after they
  confirmed that it is the right one. Never confirm it yourself.
- Exit codes: `0` success, `1` a connection failed or the doctor found a problem, `2` error with a
  message on stderr.

## Common tasks

A server with a key that exists already:

```sh
keybund keys
keybund new --name NAS --key ~/.ssh/id_ed25519 --host 192.168.1.20 --alias nas --user admin --yes
keybund test nas
```

Another server for a key Keybund knows, or a new address:

```sh
keybund edit nas --add-host 192.168.1.30 --alias backup --user admin --yes
keybund edit nas --edit-host nas --hostname 192.168.1.21 --yes
```

A new key for a second GitHub account, used below one folder:

```sh
keybund new --name Acme --provider github --folder ~/dev/acme --git-email me@acme.example --yes
keybund copy acme --print
```

Without a terminal the new key has no passphrase. If the user wants one, let them run `keybund new`
themselves; do not ask for the passphrase in the chat.

The public key then has to be added at the other end:

- GitHub, GitLab, Bitbucket: give the user the public key and the page `new` printed.
- Server: `keybund install-key nas` works without a terminal only if another key logs in already. If
  the server wants a password, let the user run it.

Then check with `keybund test acme` (`keybund test --all` for every key). A server that can only be
reached through another one gets `--proxy-jump bastion` in `new` or `edit`.

To set or change a passphrase, let the user run `keybund passphrase acme` in their terminal.

Which key is used, and what is wrong:

```sh
keybund which ~/dev/acme/app
keybund which nas
keybund doctor
```

`keybund doctor --fix` applies the safe fixes. It writes to `~/.ssh`, so say what it found first.

Replace a key (new key, added everywhere, tested; exit code 1 = still missing somewhere, run it again):

```sh
keybund rotate acme
keybund rotate acme --finish
```

Git asks for a user name although the key is set up – the remote is `https://`. List and switch such
remotes in the key's folders:

```sh
keybund remotes acme
keybund remotes acme --yes
```

Clone into the folder of the matching key:

```sh
keybund clone git@github.com:acme/app.git --key acme
```

Take over an existing `~/.ssh/config`: run `keybund import` first, which only lists the proposals,
then with the user's agreement:

```sh
keybund import --all --yes
```

Move to another computer. The file holds no keys; the user copies `~/.ssh` keys separately:

```sh
keybund export keybund-export.toml
keybund import keybund-export.toml --all --yes
```
