---
description: "profiles.toml field by field, the settings and the validation rules: the one file Keybund derives every SSH and Git config from."
---

# Configuration

Everything Keybund knows is in **`~/.config/keybund/profiles.toml`** (or
`$XDG_CONFIG_HOME/keybund/profiles.toml`); all SSH and Git files are generated from it, at any time
with `keybund apply`. Change it in the app, with the CLI or by hand.

## Example

```toml
# Keybund profiles – source of truth for all generated SSH and Git configs.

default_profile = "privat"

[settings]
projects_dir = "~/work"

[[profile]]
id = "privat"
name = "Privat"
color = "emerald"
key = { path = "~/.ssh/privat_ed25519", comment = "tristan@laptop" }
git = { name = "Tristan", email = "tristan@example.org", sign = true }
folders = ["~/dev/privat/"]
archived = false

[[profile.host]]
hostname = "github.com"
provider = "github"

[[profile.host]]
alias = "nas"
hostname = "192.168.1.20"
user = "admin"
provider = "generic"

[[profile]]
id = "acme"
name = "Acme"
color = "blue"
key = { path = "~/.ssh/acme_ed25519" }
git = { name = "", email = "tristan@acme.example", sign = false }
folders = ["~/dev/acme/"]
archived = false

[[profile.host]]
hostname = "gitlab.acme.example"
provider = "gitlab"
```

(A “profile” is what the app calls a *key*: a key file plus where it is used.)

## Top level

| Field | Type | |
|---|---|---|
| `default_profile` | string, optional | ID of the default key: Git uses it in every repository outside all Git folders (`core.sshCommand` in `index.gitconfig`). Must be an active (not archived) key. |
| `[settings]` | table, optional | see [Settings](#settings) |
| `[[profile]]` | array of tables | one entry per key |

## `[[profile]]`

| Field | Type | |
|---|---|---|
| `id` | string | Stable ID, used in file names (`<id>.gitconfig`, `known_hosts.d/<id>`). Lowercase letters, digits, `-`, `_`, at most 64 characters. Derived from the name (`Kunde C` → `kunde-c`, `ä` → `ae`). |
| `name` | string | Display name, not empty. |
| `color` | string, optional | Dot colour in the app: `emerald`, `blue`, `violet`, `amber`, `rose`, `cyan`, `orange`, `zinc`. |
| `key` | table | `path` of the **private** key (`~` allowed), optional `comment`. The public key is `<path>.pub`. |
| `git` | table, optional | Commit identity in this key's folders: `name`, `email` (empty: from `~/.gitconfig`) and `sign` (needs an `email`). |
| `folders` | array of strings | Git folders; every repository below uses this key. Stored with `~/`, symlinks resolved, trailing `/`. |
| `next_key` | table, optional | `path` and `comment` of the replacement key (`keybund rotate`), not used yet. |
| `archived` | bool | Archived keys generate nothing. |
| `[[profile.host]]` | array of tables | Git accounts and servers, see below. |

## `[[profile.host]]`

| Field | Type | |
|---|---|---|
| `hostname` | string | Hostname or IP: `github.com`, `gitlab.acme.example`, `192.168.1.20`. |
| `alias` | string, optional | SSH alias: `nas`, or `github-work` for a second account. A host with an alias gets its own `Host` block. |
| `user` | string, optional | Login user; Git providers default to `git`. |
| `port` | integer, optional | SSH port, if not 22. |
| `proxy_jump` | string, optional | Jump host (`ProxyJump`): an alias or `[user@]host[:port]`, several separated by commas. |
| `provider` | string | `github`, `gitlab`, `bitbucket` or `generic` (a server). Decides the default user, the add-key page, the pinned host keys and whether there is a `Host` block without an alias. |

**Which hosts get a `Host` block:**

- A **server** (`generic`) always, matching alias *and* hostname: `Host nas 192.168.1.20`.
- A **Git account** only **with an alias** (`Host github-work`, `HostName github.com`): a
  `Host github.com` block would apply to every key. Without an alias it is reached through the key's
  Git folders or the default key. With a jump host it gets a block with only the `ProxyJump`.

## Settings

| Field | Default | |
|---|---|---|
| `projects_dir` | `~/dev` | Where Git folders are suggested (`~/dev/<id>/`). |
| `keys_dir` | `~/.ssh` | Where new keys are created (`<keys_dir>/<id>_ed25519`). |
| `known_hosts_per_profile` | `true` | Host keys of each key's servers in `~/.ssh/known_hosts.d/<id>` (GitHub & co. stay in `~/.ssh/known_hosts`). |
| `check_updates` | `false` | The app looks once a day for a new version (public repository on GitHub). |
| `absolute_ssh_include` | `false` | Include in `~/.ssh/config` with the full path instead of `~`, for Dolphin/KIO with libssh before 0.10.2. |

Only values that differ from the default are written. Change them in the app (**Settings**) or with
`keybund config <name> <value>` (names with `-`: `projects-dir`, …; `check_updates` only in the app).
The app's language is not stored here but in the app itself (**Settings → Language**).

## Validation

Keybund refuses to save, and the doctor reports, anything that would change the meaning of the ssh or
Git files. It checks on every save and again before writing, so a broken hand edit is refused by
`keybund apply` and the app.

**IDs and hosts**

- IDs are unique. A `Host` pattern (each alias, each server's hostname) belongs to one key only.
  Several keys may use one Git provider, but not the same host twice in one key.
- Aliases and hostnames are stored in lower case: ssh matches `Host` patterns case-sensitively.
- Hostnames, aliases and users: no spaces, wildcards (`* ? !`), quotes, `# % , [ ]`, control
  characters or leading `-`.
- A jump host: letters, digits and `. _ - @ : [ ] /`, commas between several (ssh runs it through a
  shell).
- A port is not `0` (ssh would use 22).

**Folders and keys**

- Git folders must not overlap, within or across keys (`~/dev/` and `~/dev/acme/`): the later
  `includeIf` would silently win.
- Folders are absolute or start with `~/`, without `* ? [ \` or `"` (`gitdir:` patterns are globs)
  and without `.` or `..` (never matches; app and CLI resolve them before saving).
- Key paths are absolute or start with `~/`, without `"`, `%`, `${` or `\`. Paths with a space or `'`
  are quoted.
- The key file must exist when a key is added or its path changes; one that disappears later is only
  reported by the doctor.
- A signing key needs its own e-mail without spaces or `, * ? !` (it is the principal in
  `allowed_signers`).

No value may contain a line break or other control character.

## Hand edits and unknown fields

- The file is written with permissions `600`. A lock (`~/.config/keybund/.lock`) keeps app and CLI
  from overwriting each other.
- Fields Keybund does not know (a newer version, your own notes) survive a save: at the top level, in
  `[settings]` and per key (matched by `id`). Comments are not kept.
- After editing by hand, run `keybund apply` (or open the app, which shows the pending changes).

## Other files in `~/.config/keybund/`

| File | |
|---|---|
| `profiles.toml` | the configuration above |
| `git/index.gitconfig`, `git/<id>.gitconfig` | generated Git configuration, see [What Keybund writes](generated-files.md) |
| `allowed_signers` | generated, to verify SSH-signed commits |
| `last-tests.json` | last connection test per host (`<key>/<host>`) |
| `.askpass-*/` | private helper (mode `700`) that hands a new passphrase to `ssh-keygen`; only while a key is created |
| `askpass-macos` | macOS: the password dialog (`osascript`) the app gives ssh as `SSH_ASKPASS` |
| `.lock` | the lock above |

The app keeps its window size and position in `.window-state.json` in
`~/.config/de.firsttris.keybund/` (macOS: `~/Library/Application Support/de.firsttris.keybund/`).

Keybund reads `HOME`, `XDG_CONFIG_HOME` and `SSH_ASKPASS`; `KEYBUND_PASSPHRASE` sets the passphrase
of a new key when Keybund cannot ask for it (no terminal, `new --yes`). It warns when `GIT_SSH_COMMAND` or `GIT_CONFIG_GLOBAL` are
set, because they switch off its configuration (see [Troubleshooting](troubleshooting.md)).
