<div align="center">

<h1>The right SSH key, automatically.</h1>

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/screenshot-key.png">
  <img src="docs/screenshot-key-light.png" alt="Keybund app: a key and where it is used – default key for Git, the Git folder ~/dev/privat/, a GitHub account and a server, each with “add key” and “test”" width="900">
</picture>

**SSH key manager for Linux and macOS: for anyone with more than one GitHub, GitLab or Bitbucket account, a key per client or a handful of servers.**

One key per account, per client and per server, the right Git e-mail per folder. Keybund writes plain OpenSSH and Git
configuration (`Include`, `includeIf`, `core.sshCommand`) and gets out of the way: no agent, no daemon, nothing that
has to keep running. Desktop app and CLI, written in Rust, open source.

[![CI](https://github.com/firsttris/keybund/actions/workflows/ci.yml/badge.svg)](https://github.com/firsttris/keybund/actions/workflows/ci.yml)
[![Release](https://img.shields.io/github/v/release/firsttris/keybund?logo=github&label=release)](https://github.com/firsttris/keybund/releases/latest)
[![License: GPL-3.0](https://img.shields.io/badge/license-GPL--3.0-blue)](LICENSE)
[![Docs](https://img.shields.io/badge/docs-firsttris.github.io%2Fkeybund-0a0a0a?logo=astro&logoColor=white)](https://firsttris.github.io/keybund/)

[Why?](#why-keybund) •
[Features](#features) •
[Quick start](#quick-start) •
[FAQ](#faq) •
[Documentation](https://firsttris.github.io/keybund/) •
[Development](#development)

🖼️ **[Tour in pictures](https://firsttris.github.io/keybund/)**: key page, connection test, “which key?” and doctor, without installing anything

🤖 **Let an agent set it up**: give Claude Code or another coding agent this repository on your computer, see [Quick start](#quick-start)

<sub>Deutsch: Keybund ist ein SSH-Key-Manager für Linux und macOS: ein Key je GitHub-, GitLab- oder Bitbucket-Konto, je Kunde und je Server, die richtige Git-Identität je Ordner, als normale OpenSSH- und Git-Konfiguration ohne Agent und Daemon. Die App gibt es auf Deutsch und Englisch, die [Dokumentation](https://firsttris.github.io/keybund/) auf Englisch.</sub>

</div>

## Why Keybund?

**Say where a key belongs, not how.**

You have a private GitHub account and a work account. Or one key per client, a NAS and two servers. And sooner or
later `git push` answers `Permission denied (publickey)`, pushes with the wrong account, or a commit goes out with the
wrong e-mail. The fix is always the same handful of `~/.ssh/config` blocks, `includeIf` rules and `core.sshCommand`
lines: easy to get subtly wrong, hard to keep tidy. Keybund writes them for you.

**For whom?** Developers with more than one GitHub, GitLab or Bitbucket account on the same computer, freelancers and
agencies with a key and an identity per client, and anyone with a few servers, a NAS or a Raspberry Pi who wants
`ssh nas` to just work, in the terminal and in Dolphin. On Linux (x86_64; KDE, GNOME and others, Wayland and X11) and
macOS 11 or newer.

- **Works without Keybund**: the result is standard OpenSSH and Git configuration; terminal, IDE, Dolphin and cron
  jobs pick the right key on their own, and with Keybund closed or removed everything keeps working
- **Your config stays yours**: Keybund writes its own files and adds exactly one `Include` line to `~/.ssh/config`
  and one to `~/.gitconfig`, after a backup; `keybund uninstall` takes it all back
- **It checks instead of guessing**: “Which key?” asks `git` and `ssh -G`, the connection test reads `ssh -v` to see
  which key the server *really* accepted, see [Troubleshooting](https://firsttris.github.io/keybund/troubleshooting.html)
- **Safe by default**: private keys are never read, passphrases never touch the command line, host keys are confirmed
  by fingerprint instead of trusted on first use, see [Security](https://firsttris.github.io/keybund/security.html)

## Features

Briefly per area; the details are on the linked page of the [documentation](https://firsttris.github.io/keybund/).

| Area | What Keybund does |
|---|---|
| 🔑 [Keys](https://firsttris.github.io/keybund/getting-started.html) | Create Ed25519 keys (with an optional passphrase, which can also be set or changed later) or take over existing ones from `~/.ssh`, nothing is moved; an optional default key for every repository outside your Git folders |
| 📁 [Git folders and accounts](https://firsttris.github.io/keybund/guides.html#two-github-accounts-on-one-computer) | Every repository below `~/dev/client-a/` pushes with that client's key and commits with its e-mail, with the normal `git@github.com:…` URL (remotes over HTTPS are found and switched with one click); two or ten GitHub, GitLab or Bitbucket accounts by folder or by alias (`git@github-work:org/repo.git`) |
| 🔄 [Replace a key](https://firsttris.github.io/keybund/guides.html#replacing-an-old-or-leaked-key) | A new key next to the old one, added to every account and server and tested, before anything switches over |
| 🖥️ [Servers](https://firsttris.github.io/keybund/guides.html#a-server-a-nas-or-a-raspberry-pi) | `ssh nas`, `ssh 192.168.1.20`, `scp`, `rsync` and `sftp://nas` all use the right key; servers behind a jump host (`ProxyJump`) too; “add key” works like `ssh-copy-id`, and one click opens the server in your terminal or file manager |
| ✅ [Connection test](https://firsttris.github.io/keybund/app.html#where-is-this-key-used) | Step by step in plain words: connection, host key, offered key, accepted key, logged in as `@account`, and the fix when something is wrong |
| 🔍 [Which key?](https://firsttris.github.io/keybund/app.html#which-key) | Type a folder or host: Keybund asks Git and ssh what they really use, and why |
| 🩺 [Doctor](https://firsttris.github.io/keybund/troubleshooting.html) | Permissions, include positions, the agent, overriding environment variables, old entries, Dolphin's libssh, with one-click fixes |
| 📥 [Take over](https://firsttris.github.io/keybund/getting-started.html#taking-over-an-existing-setup) | Existing `Host` blocks of your `~/.ssh/config` become keys in one click; old entries are removed after a backup |
| ✍️ [Commit signing](https://firsttris.github.io/keybund/guides.html#signing-commits-with-your-ssh-key) | Sign commits with the SSH key per folder (`gpg.format=ssh`), with an allowed-signers file for local verification |
| 📦 [Clone and archive](https://firsttris.github.io/keybund/guides.html#cloning-into-the-right-folder-with-the-right-key) | Clones into the right folder with the right key, even before `includeIf` can apply; when a project ends, the key goes to `~/.ssh/archive/` and its configuration is removed, with links to remove it at the provider – and comes back with one click |
| 🛡️ [Host keys](https://firsttris.github.io/keybund/security.html#host-keys) | Fingerprints confirmed before the first connection, GitHub, GitLab and Bitbucket keys pinned, known_hosts per key |
| 💻 [Another computer](https://firsttris.github.io/keybund/guides.html#moving-to-another-computer) | Export all entries and settings to one file and import them elsewhere; the SSH keys stay out of it |
| ⌨️ [CLI](https://firsttris.github.io/keybund/command-line.html) | Everything also as `keybund …`, scriptable with `--yes` and exit codes, on the same data as the app |
| 🤖 [AI agents](https://firsttris.github.io/keybund/guides.html#letting-an-ai-agent-use-keybund) | `keybund skill install` teaches Claude Code and other agents to use Keybund instead of editing `~/.ssh/config` |

Also: English and German (follows the system language, switchable in the settings; error messages, doctor and
connection tests included), light and dark following your desktop or a fixed choice, backups of `~/.ssh/config` and
`~/.gitconfig` before the first change, and an [uninstall](https://firsttris.github.io/keybund/installation.html#uninstalling)
that can restore them.

### Runs on

| | | Notes |
|---|---|---|
| ✅ | Linux x86_64 (ARM64 from the next release) with glibc 2.35 or newer: Ubuntu 22.04+, Debian 12+, Fedora, Bazzite, Arch, openSUSE … | KDE, GNOME and others, Wayland and X11 |
| ✅ | macOS 11 or newer, Apple Silicon and Intel | passphrases in the Keychain, own password dialog |
| ✅ | GitHub, GitLab (also self-hosted), Bitbucket | “add key” opens the right page, tests show the logged-in account |
| ✅ | Any SSH server, NAS, Raspberry Pi, Gitea, Forgejo | adds the key like `ssh-copy-id` |
| ✅ | Terminal, VS Code, JetBrains, Dolphin (`sftp://`), `scp`, `rsync` | anything that uses OpenSSH or Git |
| ⏳ | Windows | not yet |

### What it writes

Keybund keeps your keys and where they are used in `~/.config/keybund/profiles.toml` and derives standard
configuration from it:

```sshconfig
# ~/.ssh/config – one line added at the top
Include ~/.ssh/config.d/keybund.conf
```

```sshconfig
# ~/.ssh/config.d/keybund.conf – a block per server, matching alias and IP
Host nas 192.168.1.20
    HostName 192.168.1.20
    User admin
    IdentityFile ~/.ssh/nas_ed25519
    IdentitiesOnly yes
    AddKeysToAgent yes
```

```ini
# ~/.config/keybund/git/index.gitconfig – included as the last entry of ~/.gitconfig
[includeIf "gitdir:~/dev/client-a/"]
	path = ~/.config/keybund/git/client-a.gitconfig

# ~/.config/keybund/git/client-a.gitconfig
[user]
	email = you@client-a.com
[core]
	sshCommand = ssh -i ~/.ssh/client-a_ed25519 -o IdentitiesOnly=yes -o AddKeysToAgent=yes
```

So `git push` in `~/dev/client-a/app` runs ssh with exactly the client's key, and `ssh nas` uses the NAS key, whoever
calls them. Why each line is there, how the includes are ordered and how backups work:
[What Keybund writes](https://firsttris.github.io/keybund/generated-files.html).

## Screenshots

<table>
  <tr>
    <td width="50%"><picture><source media="(prefers-color-scheme: dark)" srcset="docs/screenshot-home.png"><img src="docs/screenshot-home-light.png" alt="Overview: what to do, how Keybund works, a card per key"></picture><br><sub><b>Overview</b>: what to do, every key at a glance</sub></td>
    <td width="50%"><picture><source media="(prefers-color-scheme: dark)" srcset="docs/screenshot-test.png"><img src="docs/screenshot-test-light.png" alt="Connection test explained step by step: connected to github.com, host key known, key offered and accepted, logged in"></picture><br><sub><b>Connection test</b>: what ssh did, in plain words</sub></td>
  </tr>
  <tr>
    <td><picture><source media="(prefers-color-scheme: dark)" srcset="docs/screenshot-which.png"><img src="docs/screenshot-which-light.png" alt="Which key applies in ~/dev/acme/app: key, source file via includeIf, Git identity, IdentitiesOnly, agent"></picture><br><sub><b>Which key?</b>: asks Git and ssh directly</sub></td>
    <td><picture><source media="(prefers-color-scheme: dark)" srcset="docs/screenshot-config.png"><img src="docs/screenshot-config-light.png" alt="Generated configuration of a key: its gitconfig with user, sshCommand and signing"></picture><br><sub><b>Generated config</b>: exactly what is written</sub></td>
  </tr>
  <tr>
    <td><picture><source media="(prefers-color-scheme: dark)" srcset="docs/screenshot-import.png"><img src="docs/screenshot-import-light.png" alt="Taking over an existing ~/.ssh/config: two keys found, with name and optional Git folder"></picture><br><sub><b>Take over ~/.ssh/config</b>: one click, with backup</sub></td>
    <td><picture><source media="(prefers-color-scheme: dark)" srcset="docs/screenshot-doctor.png"><img src="docs/screenshot-doctor-light.png" alt="Doctor: the Include is not at the top of ~/.ssh/config, with a fix button; all other checks fine"></picture><br><sub><b>Doctor</b>: finds the classic traps, fixes them</sub></td>
  </tr>
  <tr>
    <td><picture><source media="(prefers-color-scheme: dark)" srcset="docs/screenshot-new-key.png"><img src="docs/screenshot-new-key-light.png" alt="New key: name, generate or take an existing key, optional passphrase, what it is for"></picture><br><sub><b>New key</b>: a name and what it is for</sub></td>
    <td><picture><source media="(prefers-color-scheme: dark)" srcset="docs/screenshot-clone.png"><img src="docs/screenshot-clone-light.png" alt="Clone helper: repository URL, matching keys, target folder"></picture><br><sub><b>Clone</b>: right folder, right key</sub></td>
  </tr>
</table>

## Keybund and the alternatives

Keybund is made for choosing the right key per folder and per host; it writes the configuration you would otherwise
write by hand and works next to the tools you already have.

| | What it is | Where Keybund differs |
|---|---|---|
| `~/.ssh/config` and `includeIf` by hand | The standard way, and what Keybund writes | No blocks to keep in order by hand; `IdentitiesOnly`, quoting, validation, backups and a doctor included |
| `ssh-agent`, keychain | Keep keys unlocked for the session | Keybund uses your agent and adds the rules for which key goes where, which an agent alone does not |
| SSH agents of password managers | Keys in the vault, served by their agent | Keys stay plain files in `~/.ssh`; no account, nothing that has to keep running |
| Git Credential Manager, `gh auth login` | HTTPS logins with tokens | SSH keys, also for servers and NAS, not only for Git providers |

## Quick start

Keybund is a desktop app (AppImage or `.deb` for Linux, `.dmg` for macOS) and a command-line tool (`keybund`); both
work on the same data. You need OpenSSH and Git, which are installed almost everywhere. Every release is on the
[releases page](https://github.com/firsttris/keybund/releases/latest), with a `SHA256SUMS` file.

Pick the way that suits your computer:

- **AppImage (any distribution):** `chmod +x Keybund_*_amd64.AppImage && ./Keybund_*_amd64.AppImage`; a menu entry
  is described under [Desktop app](https://firsttris.github.io/keybund/installation.html#desktop-app).
- **Debian, Ubuntu:** `sudo apt install ./keybund_*_amd64.deb`, then **Keybund** in the application menu.
- **macOS:** open `Keybund_*_universal.dmg` and drag Keybund to Applications. It is not notarized yet: the first
  start needs **System Settings → Privacy & Security → Open Anyway**.
- **Command line only:** `tar -xzf keybund-cli-*-x86_64-linux.tar.gz && install -m 755 keybund ~/.local/bin/`, see
  [Command line](https://firsttris.github.io/keybund/installation.html#command-line).
- **From source:** `just setup && just install` builds the CLI and the AppImage and installs both, see
  [Building from source](https://firsttris.github.io/keybund/installation.html#building-from-source).
- **From an agent:** Open Claude Code or another coding agent on your computer with this repository and say:
  "Install Keybund on this computer and take over my existing SSH keys, following the
  [installation guide](https://firsttris.github.io/keybund/installation.html)."

Then: **New key** → give it a name → say where it is used. Already have a `~/.ssh/config` full of `Host` blocks?
Keybund offers to take them over in one click and leaves your key files where they are. The first ten minutes are in
[First steps](https://firsttris.github.io/keybund/getting-started.html), the usual setups in
[Common setups](https://firsttris.github.io/keybund/guides.html).

> [!IMPORTANT]
> Before its first change Keybund backs up `~/.ssh/config` and `~/.gitconfig` as `*.keybund-backup`. Remove
> Keybund with **Settings → Advanced → Remove Keybund** or `keybund uninstall` *before* deleting the program, so its
> include lines go too; `--restore-backups` puts the backups back, see
> [Uninstalling](https://firsttris.github.io/keybund/installation.html#uninstalling).

## FAQ

<details>
<summary><b>How do I use two GitHub accounts on one computer?</b></summary>

Create a key per account and give each a Git folder, e.g. `~/dev/private/` and `~/dev/work/`. Every
repository below a folder pushes with its key, with the normal `git@github.com:…` remote. Or give an
account an alias and clone `git@github-work:org/repo.git`. See the
[guide](https://firsttris.github.io/keybund/guides.html#two-github-accounts-on-one-computer).
</details>

<details>
<summary><b>Does Keybund have to keep running? Does it replace ssh-agent?</b></summary>

No and no. Keybund writes configuration files and is done; ssh and Git read them on their own. It
uses your existing ssh-agent (KDE, GNOME and most desktops start one) and writes `AddKeysToAgent yes`,
so a passphrase is typed once per session.
</details>

<details>
<summary><b>Does it upload my keys or need a GitHub token?</b></summary>

No. Keybund makes no network connections of its own (looking for new versions is optional and off) and
never reads private keys. “Add key” copies the public key and opens the provider's page in your browser; on servers it logs in with ssh like
`ssh-copy-id`.
</details>

<details>
<summary><b>What happens to my existing ~/.ssh/config and ~/.gitconfig?</b></summary>

Each gets one include line, after a backup; nothing else in them is changed. Existing `Host` blocks
with their own key can be taken over, and removed afterwards if you want (again with a backup).
`keybund uninstall --restore-backups` restores both files.
</details>

<details>
<summary><b>Why does Keybund not write <code>Host github.com</code>?</b></summary>

Because a `Host github.com` block with an `IdentityFile` adds that key to every connection to GitHub
– the classic cause of pushing with the wrong account. Keybund selects the key per folder through
Git's `core.sshCommand`, and writes `Host` blocks for Git providers only with an alias.
</details>

<details>
<summary><b>Does it work with Dolphin, VS Code, JetBrains IDEs?</b></summary>

Yes – they all use OpenSSH's or Git's configuration. Dolphin reads it through libssh; for libssh
before 0.10.2 (e.g. Ubuntu 22.04) the doctor offers the include with the full path.
</details>

<details>
<summary><b>What does Keybund cost?</b></summary>

Nothing; it is open source under the GPL-3.0. A commercial license without the GPL's obligations is available via
[teufel-it.de](https://teufel-it.de).
</details>

More in the [FAQ](https://firsttris.github.io/keybund/faq.html).

## Documentation

Everything in detail, with search: **https://firsttris.github.io/keybund/**. To get going
[Installation](https://firsttris.github.io/keybund/installation.html) and
[First steps](https://firsttris.github.io/keybund/getting-started.html), for everyday use
[Common setups](https://firsttris.github.io/keybund/guides.html), [The app](https://firsttris.github.io/keybund/app.html)
and every [command](https://firsttris.github.io/keybund/command-line.html), for the background
[What Keybund writes](https://firsttris.github.io/keybund/generated-files.html) and
[Security and host keys](https://firsttris.github.io/keybund/security.html).

## Development

[![Rust](https://img.shields.io/badge/Rust-dea584?logo=rust&logoColor=white)](https://www.rust-lang.org/)
[![Tauri](https://img.shields.io/badge/Tauri-2-24c8db?logo=tauri&logoColor=white)](https://tauri.app/)
[![TypeScript](https://img.shields.io/badge/TypeScript-3178c6?logo=typescript&logoColor=white)](https://www.typescriptlang.org)
[![React](https://img.shields.io/badge/React-149eca?logo=react&logoColor=white)](https://react.dev)
[![TanStack](https://img.shields.io/badge/TanStack-Router%20%7C%20Query-ff4154?logo=reactquery&logoColor=white)](https://tanstack.com/router)
[![Bun](https://img.shields.io/badge/Bun-000000?logo=bun&logoColor=white)](https://bun.sh)

Requires Rust (stable, 1.89 or newer), Bun in the version of `packageManager` in `app/package.json`, `just`, OpenSSH
and Git, and for the desktop app the WebKitGTK development files.

```sh
packaging/toolbox.sh && toolbox enter keybund-dev   # Fedora/Bazzite: toolbox with all build dependencies
just setup          # frontend dependencies
just dev            # the app with hot reload
just dev-mock       # only the frontend, in the browser, against an in-memory demo backend
just                # lint + every test: Rust unit/snapshot/integration (real git, ssh, sshd), Vitest, Playwright
```

Setup on Debian and Ubuntu, the mock backend, bindings, screenshots and releases are under
[Development](https://firsttris.github.io/keybund/development.html), how it all fits together under
[Architecture](https://firsttris.github.io/keybund/architecture.html) and
[Modules](https://firsttris.github.io/keybund/modules.html).

| Folder | Content |
|---|---|
| `crates/core` | All logic, no UI: `profiles.toml`, rendering the SSH and Git config (pure functions), applying it with backups, doctor, connection test, host keys |
| `crates/cli` | The `keybund` command line |
| `app/src-tauri` | The Tauri 2 backend of the desktop app: thin commands over the core |
| `app/src` | The React frontend (TanStack Router and Query, shadcn/ui), with a mock backend for the browser |
| `app/e2e` | Playwright tests against the mock backend |
| `packaging` | Desktop entry, Fedora toolbox setup |
| `scripts` | Screenshots for the README and the documentation |
| `docs` | The documentation |
| `website` | `docs/` as a website (Astro Starlight) |

## Contributing

Issues and pull requests are welcome. A good bug report names the distribution or macOS version and includes the
output of `keybund doctor`. Please run `just lint` and `just test` before opening a pull request; the conventions are
under [Development](https://firsttris.github.io/keybund/development.html).

---

<div align="center">

⭐ **Like Keybund?** A [star on GitHub](https://github.com/firsttris/keybund) helps others find it.

[Report a bug](https://github.com/firsttris/keybund/issues/new) &nbsp;·&nbsp; [Request a feature](https://github.com/firsttris/keybund/issues/new) &nbsp;·&nbsp; [Documentation](https://firsttris.github.io/keybund/) &nbsp;·&nbsp; [Latest release](https://github.com/firsttris/keybund/releases/latest)

<sub>License: <a href="LICENSE">GPL-3.0</a> · © Tristan Teufel and contributors<br>
Changed versions you pass on must stay under the GPL and come with their source code; a commercial license without these obligations is available via <a href="https://teufel-it.de">teufel-it.de</a>.<br>
Keybund is not affiliated with GitHub, GitLab, Atlassian (Bitbucket), KDE or the OpenSSH project.</sub>

</div>
