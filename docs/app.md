---
description: "Every page of the Keybund desktop app: your keys and where each one is used, new keys, Which key?, doctor, clone, import and settings."
---

# The app

In the app you see where each key is used and change it. Every change is written immediately –
there is no “apply” button.

It speaks **English and German**: German for `de_*` systems, English otherwise. Switch any time under
**Settings → Language**, without a restart; error messages, doctor checks and connection tests follow.

## Layout

- **Sidebar**: **New key**, search, **Your keys** (a coloured dot and where each is used),
  **Archive**, and the tools **Which key?**, **Clone repository**, **Doctor** (with the number of
  open hints) and **Settings**.
- **Search**: filters the keys as you type. <kbd>Enter</kbd> answers *which key applies here* for a
  folder (`~/dev/acme/app`) or a host (`nas`, `github.com`).
- **Keyboard**: <kbd>Ctrl</kbd>+<kbd>K</kbd> search, <kbd>Ctrl</kbd>+<kbd>N</kbd> **New key**
  (macOS: <kbd>⌘</kbd>).
- **Status line**: **Configs up to date**, or a yellow note if a generated file was edited or deleted
  by hand. **Review & rewrite** shows the diff and writes the files again.

## Overview

![Overview: what to do, how Keybund works, and a card per key](screenshot-home.png)

- **To do**: failed connection tests, doctor hints, unused keys, entries in your `~/.ssh/config` to
  take over – or “All fine”.
- **How Keybund works**: three sentences for newcomers, can be closed.
- **Your SSH keys**: a card per key with file, uses and last successful connection. **Test all**
  tests every account and server of every key; failures show on the card and under **To do**.

## The key page

![A key page](screenshot-key.png)

The header shows name, **Default** (for the default key), file, age and **Copy public key**. The
pencil changes name and colour; the key's ID and file stay.

### Where is this key used?

One row per use:

| Row | Actions |
|---|---|
| **Default for Git** | **No longer default** |
| **Git folder**, e.g. `~/dev/privat/` | change, remove |
| **GitHub / GitLab / Bitbucket account** | **Add key** (copy the public key and open the provider's page), **Test**, change, remove |
| **Server**, e.g. `meinserver` | **Terminal**, **Files**, **Add key** (put it into `authorized_keys`, like `ssh-copy-id`), **Test**, change, remove |

**Add:** **Git folder**, **Git account** or **Server**.

- **Change** (pencil): a server with a new IP keeps key, alias and user; its last test is forgotten.
  Changing a Git folder moves no repositories.
- **Remove** (bin): at once; **Undo** in the message at the bottom brings it back.

#### Terminal and Files

Only for servers: **Terminal** opens `ssh meinserver`, **Files** opens `sftp://meinserver` in the file
manager.

- Linux terminal: `xdg-terminal-exec` or `x-terminal-emulator`, else the first one found (Konsole,
  Ptyxis, GNOME Terminal, kitty …).
- macOS: **Files** needs an sftp client such as Cyberduck, Finder has no sftp.

#### HTTPS remotes

A note says if repositories in the Git folders reach one of the accounts over `https://`: Git asks
for user name and token there, the key takes no part. **Switch to SSH** changes their remotes;
**Which repositories?** first shows old and new address.

#### Testing a connection

![The connection test explains each step](screenshot-test.png)

- Before the first connection to a new server, check its host key fingerprint; ssh connects only
  after **Fingerprint matches**.
- The result stays under its row until you close it with ×; the row keeps the last result, also of a
  test from the command line. A key shows as failed if any of its hosts failed.
- **Details: what happened during the test** explains each step, shows the command to run yourself
  and, on request, ssh's complete output.
- On failure the row offers the fix: add the key, or “Logged in, but with ~/.ssh/id_ed25519 instead
  of this key”.

### The key

Public key, fingerprint, file and badges: **Loaded in the agent** (no passphrase prompt), **Key file
missing**, **Older than 2 years – rotate**.

- **Change passphrase …** sets, changes or removes it (`ssh-keygen -p`). Nothing changes at GitHub
  or on servers.
- **Replace key …** creates a new key and lists where it has to go: **Copy and open page** (GitHub,
  GitLab, Bitbucket) or **Add to server** (the old key logs in), then test. The old key stays in use
  until **Switch over**, which archives it – take days if you like. **Cancel replacement** deletes
  the new key.

### Git identity and signing

Name and e-mail for commits in this key's Git folders; empty means “as in `~/.gitconfig`” (also
without a Git folder). **Sign commits** signs every commit there with this key – see
[Signing commits](guides.md#signing-commits-with-your-ssh-key).

### Manage

- **Archive** moves the key pair to `~/.ssh/archive/`, removes everything Keybund wrote for it and
  lists the pages where you should remove the key at the provider.
- The archived key's page stays: **Reactivate** brings it back with folders, accounts and servers,
  **Delete for good** removes the entry and its files in the archive.

### Generated config

The second tab shows what Keybund writes for this key: its gitconfig, its lines in
`index.gitconfig`, its `Host` blocks and the include lines in your files, each explained.

![The generated configuration of a key](screenshot-config.png)

## New key

![New key](screenshot-new-key.png)

Fill in:

- **Name**;
- **Generate a new key** (Ed25519) or **Use an existing key** (from `~/.ssh`);
- **Passphrase** (optional); the comment is under **More options**;
- **What is it for?** Git folder, Git account, server or later.

**Create key** opens the key page with the form for that purpose.

## Which key?

![Which key applies in ~/dev/acme/app: the key, where the setting comes from, the identity, the agent](screenshot-which.png)

Type a folder or host; Keybund asks Git and ssh what they would actually use:

- **folder**: `git config --show-origin core.sshCommand`, `user.name` and `user.email` there, and
  which `includeIf` brought it in (also for linked worktrees);
- **host**: `ssh -G <host>` – key, `IdentitiesOnly`, hostname, user, port;
- **both**: whether the agent holds the key, and what is off (an own `core.sshCommand` in the
  repository, an HTTPS remote, a missing key file, no agent).

## Doctor

![Doctor: one problem with a fix button, everything else fine](screenshot-doctor.png)

Checks permissions, include lines, environment variables that switch Keybund off, the agent, old
entries in `~/.ssh/config` and Dolphin, with **Fix** where it is safe.
[All checks](troubleshooting.md#doctor-checks).

## Clone repository

1. Paste an SSH URL: `git@github.com:org/repo.git` or `ssh://…` (IPv6 in brackets:
   `ssh://git@[2001:db8::1]/org/repo.git`).
2. Click **Check**, pick the key if several fit, adjust the target folder.

Keybund clones with that key directly; the folder rule (`includeIf`) cannot apply before the
repository exists.

![Clone helper: the repository URL, the keys that fit and the target folder](screenshot-clone.png)

## Take over existing SSH config

![Taking over an existing ~/.ssh/config](screenshot-import.png)

One card per key found in `~/.ssh/config`, with a name, an optional Git folder and (recommended)
removing the old entries, with a backup.
[More](getting-started.md#taking-over-an-existing-setup).

## Settings

![Settings: default key, folders for new repositories and keys, language, appearance](screenshot-settings.png)

| Setting | What it does |
|---|---|
| **Default key for Git** | a key, or **None – ssh chooses itself** |
| **New keys** | **Folder for Git repositories** (suggested Git folders, `~/dev`) and **Folder for keys** (`~/.ssh`) |
| **Language** | like the system, **English** or **Deutsch** |
| **Appearance** | like the system (follows light/dark while the app is open), **Light** or **Dark** |
| **Move to another computer** | **Export …** / **Import …** all entries and settings, without SSH keys; you choose what to import, a differing entry is replaced only if ticked ([guide](guides.md#moving-to-another-computer)) |
| **Keys in ~/.ssh** | **Show keys** lists every key pair with fingerprint, comment and age; **Take over as key** adds unknown ones |
| **About Keybund** | version, license, source code; **Tell me about new versions** (off by default) asks GitHub once a day and shows a release under **To do** |

Under **Advanced**:

- **Server fingerprints per key (known_hosts)**: each key's server host keys in
  `~/.ssh/known_hosts.d/<key>` (on by default);
- **Include with the full path** instead of `~` in `~/.ssh/config`, for Dolphin with an old libssh;
- **Paths**: where Keybund keeps its files;
- **Remove Keybund**: takes back everything Keybund wrote, with a preview.

## Without the desktop: the browser preview

`just dev-mock` runs the interface in a browser with demo data; nothing on your computer is touched.
See [Development](development.md#the-mock-backend).
