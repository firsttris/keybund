---
description: "Every keybund command and option, with exit codes and scripting: manage SSH keys and their Git and server rules from the terminal."
---

# Command line

`keybund` does everything the app does, on the same `~/.config/keybund/profiles.toml`, so you can
switch at any time. It speaks English; `keybund --help` and `keybund <command> --help` list every
option.

```text
keybund list [--all]                       keys with fingerprint, Git folders and hosts
keybund show <KEY>                         one key in detail, with its public key
keybund new [options]                      create a key (asks in the terminal, or all via options)
keybund edit <KEY> [options]               change name, folders, hosts, identity, signing, key file
keybund copy <KEY> [--print]               public key to the clipboard
keybund install-key <KEY> [--host H]       add the key: on servers like ssh-copy-id, at GitHub/GitLab/Bitbucket copy & open page
keybund trust <KEY> [--host H] [--yes]     check and confirm the host keys of a key's servers
keybund test <KEY> [--host H] | --all      connection test
keybund which [PATH|HOST]                  which key is used here – and why?
keybund clone <URL> [--key KEY] [--dest D] clone into the Git folder of the matching key
keybund remotes [KEY] [--yes]              find repositories with HTTPS remotes in the Git folders, switch them to ssh
keybund apply [--dry-run] [--yes]          show the diff of the generated files and write them
keybund doctor [--fix]                     run all checks, optionally fix what can be fixed
keybund keys                               key pairs in ~/.ssh
keybund import [--all] [--yes] [--keep-old]   take over an existing ~/.ssh/config
keybund export [FILE] [--force]            all entries and settings for another computer, without SSH keys
keybund import FILE [--all] [--yes] [--replace]   import such a file
keybund default <KEY> | --unset            set or remove the default key
keybund config [NAME] [VALUE]              show or change settings
keybund skill [install] [--dir DIR]        instructions for AI agents
keybund archive <KEY> [--yes]              move a key to ~/.ssh/archive, remove its configuration
keybund passphrase <KEY>                  set, change or remove the passphrase of a key
keybund rotate <KEY> [--finish|--cancel]   replace a key: new key, add it everywhere, test, switch
keybund restore <KEY>                      bring an archived key back
keybund delete <KEY> [--yes]               delete an archived key for good
keybund uninstall [--restore-backups] [--purge] [--yes]   remove everything Keybund wrote
```

`<KEY>` is a key's ID (`client-c`), shown by `keybund list`. `--host` takes an alias or hostname/IP.

## Exit codes and scripting

| Code | Meaning |
|---|---|
| `0` | success; for `test`, `install-key` and `trust`: every host worked; for `doctor`: no problems |
| `1` | `test`, `install-key`, `trust`: at least one host failed; `doctor`: at least one problem |
| `2` | error (invalid input, missing file, a refused write …), with a message on stderr |

Commands that write show the changes and ask first; `--yes` (`-y`) skips the question. Without a
terminal (script, cron, CI):

- add `--yes`, and give `new` all its answers as options;
- without `--yes`, `new` still creates key and profile but leaves your own files alone; finish with
  `keybund apply --yes`.

## Keys

### `keybund list`

Active keys with fingerprint, Git folders, hosts and default marker. `--all` adds archived keys.

### `keybund show <KEY>`

File, fingerprint, age, comment, Git identity, signing, folders, hosts, each host's last connection
test and the public key line.

### `keybund new`

Creates a key. Without options it asks for everything in the terminal; with options it runs without
questions:

```sh
keybund new --name "Client C" --provider github --folder ~/dev/client-c \
  --git-email tristan@client-c.com --yes
keybund new --name NAS --key ~/.ssh/id_ed25519 --host 192.168.1.20 --alias nas --user admin --yes
```

| Option | |
|---|---|
| `--name NAME` | display name, e.g. `"Client C"` |
| `--id ID` | ID, default: derived from the name (`client-c`); lowercase letters, digits, `-`, `_` |
| `--color COLOR` | colour in the app: `emerald`, `blue`, `violet`, `amber`, `rose`, `cyan`, `orange`, `zinc` |
| `--provider github\|gitlab\|bitbucket\|generic` | where the key is used |
| `--host HOST` | hostname, e.g. `github.com`, `gitlab.company.com`, `192.168.1.20` |
| `--alias ALIAS` | SSH alias for a server (`nas`) or a second account (`github-work`) |
| `--user USER`, `--port PORT` | login user and port of a server |
| `--proxy-jump HOST` | reach the server through another one: an alias or `user@host:port` |
| `--folder DIR` | Git folder (repeatable; created if missing) |
| `--git-name`, `--git-email` | identity for commits in the folders; empty: as in `~/.gitconfig` |
| `--sign` | sign commits with this key |
| `--key PATH` | take an existing key instead of generating one |
| `--comment TEXT` | comment of a new key |
| `--default` | make it the default key for Git |
| `--no-apply` | only save it in `profiles.toml`, do not write configuration |
| `--no-browser` | do not open the provider's page to add the key |
| `--yes`, `-y` | no questions |

A new key is generated with `ssh-keygen -t ed25519`; a passphrase never appears on a command line.
Without a terminal or with `--yes`, `KEYBUND_PASSPHRASE` sets it (empty:
none).

### `keybund edit <KEY>`

Changes a key; what you do not give stays.

```sh
keybund edit client-c --add-host gitlab.client-c.com --provider gitlab
keybund edit privat --edit-host nas --hostname 192.168.1.21
keybund edit privat --sign
```

| Option | |
|---|---|
| `--name`, `--color` | display name and colour |
| `--add-folder DIR`, `--remove-folder DIR` | Git folders (repeatable) |
| `--git-name`, `--git-email` | identity for commits |
| `--sign`, `--no-sign` | commit signing on or off |
| `--add-host HOST` with `--alias`, `--user`, `--port`, `--proxy-jump`, `--provider` | add a Git account or server |
| `--edit-host HOST` with `--hostname`, `--alias`, `--user`, `--port`, `--proxy-jump`, `--provider` | change a host (alias or hostname); `--alias ""`, `--user ""` and `--proxy-jump ""` remove the value |
| `--remove-host HOST` | remove a host (alias or hostname; repeatable) |
| `--key PATH` | use another existing key file |
| `--no-apply` | only change `profiles.toml` |
| `--yes`, `-y` | write without asking |

### `keybund copy <KEY> [--print]`

Copies the public key (`wl-copy` on Wayland, `xclip` or `xsel` on X11, `pbcopy` on macOS). `--print`
writes it to stdout: `keybund copy nas --print | ssh admin@nas 'cat >> …'`.

### `keybund keys`

Every key pair in `~/.ssh` with fingerprint, comment, age and the Keybund key using it.

### `keybund default <KEY>` / `keybund default --unset`

Git uses the default key in every repository outside your Git folders; after `--unset` ssh chooses
there itself. The doctor warns if a default key overrides your own `core.sshCommand` in
`~/.gitconfig`.

### `keybund archive <KEY>`

Moves the key pair to `~/.ssh/archive/` (a file another active key uses stays), removes its folders
and `Host` blocks, moves its known_hosts file along and prints where to remove the key at the
provider.

### `keybund passphrase <KEY>`

Runs `ssh-keygen -p`, which asks for the old and new passphrase (empty: none). The key stays the same.

### `keybund rotate <KEY> [--finish [--yes] | --cancel]`

Replaces a key without locking you out:

1. `keybund rotate <KEY>` creates the new key (passphrase optional; without a terminal
   `KEYBUND_PASSPHRASE`), tests it on all hosts, adds it to servers (the old key logs in) and prints
   the page for GitHub, GitLab and Bitbucket. Exit code 1: still missing somewhere, add it and run the
   command again.
2. `--finish` switches over and moves the old key to `~/.ssh/archive/`. If the new key does not work
   everywhere yet, it asks first (without a terminal: `--yes`).

`--cancel` deletes the new key. Until `--finish` the old key stays in use.

### `keybund restore <KEY>` / `keybund delete <KEY> [--yes]`

For archived keys only:

- `restore` moves the files back to the folder for new keys and rewrites the configuration. It refuses
  if another key took a folder or alias meanwhile.
- `delete` removes the entry and its files in `~/.ssh/archive/` for good (without a terminal:
  `--yes`).

## Connections

### `keybund test <KEY> [--host H]` / `keybund test --all`

Tests each host of the key (with `--host` only `H`; with `--all` every host of every key), each with
exactly its key (`IdentitiesOnly=yes`, no password login). Success reads “Connected as @user” or “Login successful”;
failure shows the steps, the command to try and the next step (e.g. `keybund install-key …`). The app
shows each host's last result.

A login with a *different* key (from your `~/.ssh/config` or the agent) counts as a failure.

### `keybund install-key <KEY> [--host H]`

- **Server:** like `ssh-copy-id`: logs in the way that already works (another key, or the password)
  and appends the public key to `~/.ssh/authorized_keys`, creating `~/.ssh` if needed. No duplicates.
- **GitHub, GitLab, Bitbucket:** copies the key and opens the page where you paste it.

### `keybund trust <KEY> [--host H] [--yes]`

Fetches the servers' host keys (`ssh-keyscan`), shows the fingerprints and, after you confirm, stores
them in `~/.ssh/known_hosts.d/<key>` (or `~/.ssh/known_hosts`). `test` and `install-key` ask the same
on first contact.

> [!WARNING]
> `--yes` accepts without asking. Use it only if you checked the fingerprint some other way.

### `keybund which [PATH|HOST]`

Asks Git and ssh which key is used here (default: the current directory; folders via
`git config --show-origin`, also in linked worktrees, hosts via `ssh -G`):

```text
$ keybund which nas
nas
  Key            ~/.ssh/nas_ed25519
  Fingerprint    SHA256:…
  Name           NAS
  Source         ~/.ssh/config.d/keybund.conf · via Host nas
  Target         admin@192.168.1.20:22
  IdentitiesOnly yes, only this key is offered
  Agent          loaded
```

### `keybund clone <URL> [--key KEY] [--dest DIR]`

Clones with the key that has the URL's host (asks if several fit) into
`<Git folder>/<repository name>` or `--dest`. The key is not stored in the repository
(`git -c core.sshCommand=… clone`); the folder rule applies from then on.

### `keybund remotes [KEY] [--yes]`

Finds repositories in the Git folders whose remote reaches an account of the key over `https://`
(no SSH key takes part) and offers to switch them with `git remote set-url`:
`https://github.com/org/app.git` becomes `git@github.com:org/app.git`. Other hosts are left alone.

## Configuration files

### `keybund apply [--dry-run] [--yes]`

Shows a diff of the generated files and writes them after you confirm; `--dry-run` only shows it.
`new`, `edit`, `default`, `import` and `archive` apply by themselves. Run `apply` after editing
`profiles.toml` by hand, after an update, or when a generated file was changed.

### `keybund doctor [--fix]`

Runs every [check](troubleshooting.md#doctor-checks); exit code `1` if something needs attention.
`--fix` fixes permissions of `~/.ssh` and the keys, moves the include to the top, writes pending
changes, removes old entries a key now covers and sets the full-path include for Dolphin.

### `keybund import [--all] [--yes] [--keep-old]`

Takes over `Host` blocks with their own `IdentityFile` from `~/.ssh/config`. Asks per proposal, or
takes all with `--all` (blocks with a missing key file are skipped). Then offers to remove the taken-over
blocks, with a backup; `--keep-old` leaves them.

### `keybund export [FILE] [--force]`

Writes all entries and settings to `FILE` or stdout. No SSH keys, but your server and account names,
so only you can read the file.

### `keybund import FILE [--all] [--yes] [--replace]`

Imports such a file or a plain `profiles.toml`, asking per entry. `--all` takes the new ones, `--yes`
writes without asking. An entry that differs here stays unless you choose it or pass `--replace`.
Missing key files are listed at the end. See
[Moving to another computer](guides.md#moving-to-another-computer).

### `keybund config [NAME] [VALUE]`

Shows all settings, one, or changes it:

```sh
keybund config projects-dir ~/work
```

| Name | Default | |
|---|---|---|
| `projects-dir` | `~/dev` | parent folder for suggested Git folders (`~/dev/<key>/`) |
| `keys-dir` | `~/.ssh` | where new keys are created |
| `known-hosts-per-profile` | `true` | host keys of each key's servers in `~/.ssh/known_hosts.d/<key>` |
| `absolute-ssh-include` | `false` | include with the full path instead of `~` (Dolphin with libssh < 0.10.2) |

Booleans accept `true`/`false`, `on`/`off`, `1`/`0` (and the German `ja`/`nein`, `an`/`aus`).

### `keybund skill` / `keybund skill install [--dir DIR]`

Prints instructions for AI agents, or installs them as a Claude Code skill in
`~/.claude/skills/keybund/` (below `CLAUDE_CONFIG_DIR` if set); `--dir` names another agent's skills
folder. Run it again after updating Keybund; a different existing file is kept as
`SKILL.md.keybund-backup`.
[Letting an AI agent use Keybund](guides.md#letting-an-ai-agent-use-keybund).

### `keybund uninstall [--restore-backups] [--purge] [--yes]`

Shows, then removes everything Keybund wrote: generated files and the include lines in
`~/.ssh/config` and `~/.gitconfig`. `--restore-backups` instead restores those two files from before
Keybund. `--purge` also deletes `profiles.toml`. Keys are never deleted.
