---
description: "Every page of the Keybund desktop app: your keys and where each one is used, new keys, Which key?, doctor, clone, import and settings."
---

# The app

The desktop app is the comfortable way to use Keybund: a sidebar with your keys, a page per key that
answers “where is this key used?”, and tools for the rest. Every change is written immediately –
there is no “apply” button to forget.

The app speaks **English and German**. It follows the language of your system (German for `de_*`,
English for everything else) and can be switched under **Settings → Language** at any time – without a
restart. Error messages, doctor checks and connection tests follow the chosen language too.

## Layout

- **Sidebar** – **New key**, a search field, **Your keys** with a coloured dot and a one-line summary
  of where each is used, **Archive** and the tools at the bottom: **Which key?**, **Clone
  repository**, **Doctor** (with the number of open hints) and **Settings**.
- **Search** – filters the keys as you type. Press <kbd>Enter</kbd> and it answers *which key applies
  here* for a folder (`~/dev/acme/app`) or a host (`nas`, `github.com`).
- **Keyboard** – <kbd>Ctrl</kbd>+<kbd>K</kbd> goes to the search, <kbd>Ctrl</kbd>+<kbd>N</kbd> to **New
  key** (<kbd>⌘</kbd> instead of <kbd>Ctrl</kbd> on macOS).
- **Status line** – at the bottom of each page: **Configs up to date** with the time they were last
  written, or a yellow note if a generated file no longer matches – usually because it was edited or
  deleted by hand. **Review & rewrite** shows the diff and writes the files again.

## Overview

![Overview: what to do, how Keybund works, and a card per key](screenshot-home.png)

**Overview** shows

- **To do**: failed connection tests, hints from the doctor, keys that are not used anywhere yet, and
  an offer to take over entries from your `~/.ssh/config` – or “All fine”;
- **How Keybund works**: three sentences for newcomers, can be closed;
- **Your SSH keys**: a card per key with its file, what it is used for and when it last connected
  successfully. **Test all** tests every account and server of every key, one after the other; failures
  show up on the card and under **To do**.

## The key page

![A key page](screenshot-key.png)

The header shows the key's name, **Default** if it is the default key, its file and age, and
**Copy public key**. The pencil next to the name changes name and colour; the key's ID and file stay.

### Where is this key used?

One row per use, each with a short explanation in plain words:

| Row | Actions |
|---|---|
| **Default for Git** | **No longer default** |
| **Git folder**, e.g. `~/dev/privat/` | change, remove |
| **GitHub / GitLab / Bitbucket account** | **Add key** (copy the public key and open the provider's page), **Test**, change, remove |
| **Server**, e.g. `meinserver` | **Terminal**, **Files**, **Add key** (put the key into `authorized_keys`, like `ssh-copy-id`), **Test**, change, remove |

The bin removes a use at once; **Undo** in the message at the bottom brings it back. The pencil turns a row into its form: a server that got a new IP keeps its key, alias and user. The
last test is forgotten then, it was about the old address. Changing a Git folder moves no
repositories, it only says where the key applies.

**Terminal** opens `ssh meinserver` in your terminal, **Files** opens `sftp://meinserver` in the file
manager. Both only exist for servers: GitHub & co. offer neither a shell nor sftp. On Linux the
terminal is the one of `xdg-terminal-exec` or `x-terminal-emulator`, else the first one found
(Konsole, Ptyxis, GNOME Terminal, kitty …). On macOS **Files** needs an sftp client such as
Cyberduck, Finder has no sftp.

**Add:** **Git folder**, **Git account**, **Server**. If repositories in the key's Git folders reach one of its
accounts over `https://`, a note says so: Git logs in with a user name and token there, the key takes
no part. **Switch to SSH** changes their remotes; **Which repositories?** shows the old and new address
of each first. A test result stays under its row until you close it with ×, like the hint after **Add key** – and on the next visit the row still says how its last test went (also a test from the command line). The sidebar and the overview sum it up per key: if any of its hosts failed, the key shows the failure. **Details:
what happened during the test** explains each step of the ssh connection, shows the command to run
it yourself and, on request, ssh's complete output.

![The connection test explains each step](screenshot-test.png)

Before the first connection to a new server, a dialog shows its host key fingerprint; only after
**Fingerprint matches** does ssh connect. When a test fails, the row offers the fix that fits: the
button to add the key, or the hint that a different key was accepted (“Logged in, but with
~/.ssh/id_ed25519 instead of this key”).

### The key

The public key, the fingerprint and the file, plus badges: **Loaded in the agent** (no passphrase
prompt), **Key file missing** or **Older than 2 years – replace**.

**Change passphrase …** sets, changes or removes the passphrase of the key file (`ssh-keygen -p`). The key
itself stays the same, nothing has to be changed at GitHub or on servers.

**Replace key …** creates a new key next to the old one. A card lists every account and server where the
new key has to go: **Copy and open page** for GitHub, GitLab and Bitbucket, **Add to server** for servers
(the old key logs in for that), and a test with the new key. The old key stays in use until **Switch
over**, which moves it to the archive; you can take days for it. **Cancel replacement** deletes the new
key again.

### Git identity and signing

The name and e-mail for commits in this key's Git folders. Empty means “as in `~/.gitconfig`”, and
the global identity is shown as a hint. Without a Git folder the card explains that the global
identity applies. **Sign commits** signs every commit in the key's folders with this SSH key – see
[Signing commits](guides.md#signing-commits-with-your-ssh-key).

### Manage

**Archive** moves the key pair to `~/.ssh/archive/`, removes everything Keybund wrote for it and lists
the pages where you should remove the key at the provider. The page of an archived key stays, as a
record of what it was used for. There, **Reactivate** brings it back with its folders, accounts and
servers, and **Delete for good** removes the entry and the key files in the archive.

### Generated config

The second tab shows exactly what Keybund writes for this key: its gitconfig, its lines in
`index.gitconfig`, its `Host` blocks and the include lines in your own files – with a sentence on
what each file is for.

![The generated configuration of a key](screenshot-config.png)

## New key

![New key](screenshot-new-key.png)

A single short form: **Name**, **Generate a new key** (Ed25519) or **Use an existing key** (from
`~/.ssh`), an optional **Passphrase**, under **More options**, the comment, and
**What is it for?** – Git folder, Git account, server or later. After **Create key** the key page opens with
the form for that purpose.

## Which key?

![Which key applies in ~/dev/acme/app: the key, where the setting comes from, the identity, the agent](screenshot-which.png)

Type a folder or host and Keybund asks Git and ssh what they would actually use – not what Keybund
thinks they should use:

- for a **folder**: `git config --show-origin core.sshCommand`, `user.name` and `user.email` inside
  it, and which `includeIf` brought it in (also for linked worktrees);
- for a **host**: `ssh -G <host>` – the key, `IdentitiesOnly`, hostname, user and port;
- for both: whether the key is loaded in the agent, and notes when something is off (a repository
  with its own `core.sshCommand` that overrides the folder rule, a remote over HTTPS, where no SSH
  key takes part, a missing key file, no agent).

## Doctor

![Doctor: one problem with a fix button, everything else fine](screenshot-doctor.png)

Checks everything Keybund depends on – permissions, the position of the include lines, environment
variables that switch Keybund off, the agent, old entries in `~/.ssh/config`, Dolphin – and offers
**Fix** where a fix is safe. All checks are listed in
[Troubleshooting](troubleshooting.md#doctor-checks).

## Clone repository

Paste an SSH URL (`git@github.com:org/repo.git` or `ssh://…`; an IPv6 address goes in brackets,
`ssh://git@[2001:db8::1]/org/repo.git`), click **Check**, pick the key if
several fit and adjust the target folder. Keybund clones with that key directly, because `includeIf`
cannot apply before the repository exists.

![Clone helper: the repository URL, the keys that fit and the target folder](screenshot-clone.png)

## Take over existing SSH config

![Taking over an existing ~/.ssh/config](screenshot-import.png)

One card per key found in `~/.ssh/config` with a name and an optional Git folder, and the recommended
option to remove the old entries afterwards (with a backup). Details in
[First steps](getting-started.md#taking-over-an-existing-setup).

## Settings

![Settings: default key, folders for new repositories and keys, language, appearance](screenshot-settings.png)

- **Default key for Git** – the default key, or **None – ssh chooses itself**.
- **New keys** – **Folder for Git repositories** (where Git folders are suggested, `~/dev`) and
  **Folder for keys** (where new keys are created, `~/.ssh`).
- **Language** – like the system, **English** or **Deutsch**.
- **Appearance** – the colour scheme: like the system (follows the light or dark mode of your desktop,
  also while the app is open), **Light** or **Dark**.
- **Move to another computer** – **Export …** writes all entries and settings to one file, **Import …**
  reads it on the other computer: every entry with its state (new, already here, different here), then
  the ones you choose. An entry that differs is replaced only if you tick it. SSH keys are not in the
  file; see [Moving to another computer](guides.md#moving-to-another-computer).
- **Keys in ~/.ssh** – **Show keys** opens a page with every key pair in `~/.ssh`, its fingerprint,
  comment and age; keys Keybund does not know yet can be taken over with **Take over as key**.
- **About Keybund** – version, license and source code, and **Tell me about new versions** (off by
  default): the app then asks GitHub once a day and shows a new release under **To do**.
- **Advanced**:
    - **Server fingerprints per key (known_hosts)** – keep the host keys of each key's servers in
      `~/.ssh/known_hosts.d/<key>` (on by default);
    - **Include with the full path** – write the include in `~/.ssh/config` with the full path instead
      of `~`, for Dolphin with an old libssh;
    - **Paths** – where Keybund keeps its files;
    - **Remove Keybund** – takes back everything Keybund wrote, with a preview.

## Without the desktop: the browser preview

The same interface runs in a browser against an in-memory demo backend (`just dev-mock`), which is
what the screenshots and the end-to-end tests use. Nothing on your computer is touched there. See
[Development](development.md#the-mock-backend).
