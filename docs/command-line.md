---
description: "Every keybund command and option, with exit codes and scripting: manage SSH keys and their Git and server rules from the terminal."
---

# Command line

`keybund` does everything the app does, from the terminal. It works on the same
`~/.config/keybund/profiles.toml`, so you can switch between app and CLI at any time. It speaks
English; `keybund --help` and `keybund <command> --help` list every option.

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

`<KEY>` is a key's ID (`client-c`), shown by `keybund list`. Hosts (`--host`) are given by alias or
hostname/IP.

## Exit codes and scripting

| Code | Meaning |
|---|---|
| `0` | success; for `test`, `install-key` and `trust`: every host worked; for `doctor`: no problems |
| `1` | `test`, `install-key`, `trust`: at least one host failed; `doctor`: at least one problem |
| `2` | error (invalid input, missing file, a refused write …), with a message on stderr |

Commands that write show what will change and ask first. `--yes` (`-y`) skips the question. Without
a terminal – in a script, a cron job, CI – a question cannot be asked: such a command then needs
`--yes`, and `new` needs all of its answers as options. Without `--yes` the key and the profile are
still created, only your own files stay untouched; `keybund apply --yes` finishes the job.

## Keys

### `keybund list`

Lists the active keys with fingerprint, Git folders, hosts and whether one is the default. `--all`
also shows archived keys.

### `keybund show <KEY>`

Everything about one key: file, fingerprint, age, comment, Git identity, signing, folders, hosts, the
last connection test of each host and the public key line, ready to paste.

### `keybund new`

Creates a key. Without options it asks in the terminal: name, generate or take an existing key, a
passphrase, provider and host, Git folder and identity. With options it runs without questions:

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

```sh
keybund new --name "Client C" --provider github --folder ~/dev/client-c \
  --git-email tristan@client-c.com --yes
keybund new --name NAS --key ~/.ssh/id_ed25519 --host 192.168.1.20 --alias nas --user admin --yes
```

A new key is generated with `ssh-keygen -t ed25519`. With a passphrase, it is handed to
`ssh-keygen` through a private askpass helper, never on the command line (where other users could see
it in the process list).

### `keybund edit <KEY>`

Changes an existing key. Everything not given stays as it is.

| Option | |
|---|---|
| `--name`, `--color` | display name and colour |
| `--add-folder DIR`, `--remove-folder DIR` | Git folders (repeatable) |
| `--git-name`, `--git-email` | identity for commits |
| `--sign`, `--no-sign` | commit signing on or off |
| `--add-host HOST` with `--alias`, `--user`, `--port`, `--proxy-jump`, `--provider` | add a Git account or server |
| `--edit-host HOST` with `--hostname`, `--alias`, `--user`, `--port`, `--proxy-jump`, `--provider` | change a host (alias or hostname); what is not given stays, `--alias ""`, `--user ""` and `--proxy-jump ""` remove the value |
| `--remove-host HOST` | remove a host (alias or hostname; repeatable) |
| `--key PATH` | use another existing key file |
| `--no-apply` | only change `profiles.toml` |
| `--yes`, `-y` | write without asking |

```sh
keybund edit client-c --add-host gitlab.client-c.com --provider gitlab
keybund edit privat --edit-host nas --hostname 192.168.1.21
keybund edit privat --sign
```

### `keybund copy <KEY> [--print]`

Copies the public key to the clipboard (`wl-copy` on Wayland, `xclip` or `xsel` on X11). `--print`
writes it to stdout instead – handy for `keybund copy nas --print | ssh admin@nas 'cat >> …'`.

### `keybund keys`

Every key pair in `~/.ssh` with fingerprint, comment and age, and which Keybund key uses it.

### `keybund default <KEY>` / `keybund default --unset`

Sets the default key: Git uses it in every repository outside your Git folders. `--unset` removes it,
so ssh chooses on its own there again. The doctor warns if a default key would override a
`core.sshCommand` you set yourself in `~/.gitconfig`.

### `keybund archive <KEY>`

Moves the key pair to `~/.ssh/archive/`, removes the key's Git folders and `Host` blocks from the
generated files, moves its known_hosts file along and prints the pages where you should remove the
key at the provider. A key file that another active key still uses stays where it is.

### `keybund passphrase <KEY>`

Runs `ssh-keygen -p` on the key file, which asks for the old and the new passphrase on the terminal (empty:
none). The key itself stays the same.

### `keybund rotate <KEY> [--finish [--yes] | --cancel]`

Replaces a key without locking you out. The first run creates the new key (with a passphrase if you
like; without a terminal `KEYBUND_PASSPHRASE`); every run tests it on all hosts of the key, adds it to
servers that do not know it yet – the old key logs in – and prints the page for GitHub, GitLab and
Bitbucket. Exit code 1 means it is still missing somewhere: add it and run the command again. The old key
stays in use until `--finish`, which switches the configuration and moves the old key to
`~/.ssh/archive/`; if the new key does not work everywhere yet, it asks first (`--yes` without a terminal).
`--cancel` deletes the new key.

### `keybund restore <KEY>` / `keybund delete <KEY> [--yes]`

For archived keys only. `restore` moves the key files back into the folder for new keys and writes its
configuration again, with every folder, account and server it had. It refuses if another key took one
of the folders or aliases meanwhile. `delete` removes the entry and its files in `~/.ssh/archive/` for
good; without a terminal it needs `--yes`.

## Connections

### `keybund test <KEY> [--host H]` / `keybund test --all`

Tests the connection to each host of the key (only `H`, or with `--all` every host of every key) with exactly this key
(`IdentitiesOnly=yes`, no password login). Prints the result per host – “Connected as @user” on
GitHub/GitLab/Bitbucket, “Login successful” on a server – and, on failure, the steps of the
connection, the command to try yourself and the next step (e.g. `keybund install-key …`). Each
host's result is remembered (also with `--host`) and shown on its row in the app.

A login that succeeds with a *different* key (one from your own `~/.ssh/config` or the agent) counts
as a failure: Keybund reads from `ssh -v` which key the server accepted.

### `keybund install-key <KEY> [--host H]`

- **Server:** like `ssh-copy-id` – logs in the way that already works (another key, or the password,
  asked in the terminal) and appends the public key to `~/.ssh/authorized_keys`, creating `~/.ssh`
  with the right permissions if needed. A key that is already there is not added twice.
- **GitHub, GitLab, Bitbucket:** copies the public key and opens the page where you paste it.

### `keybund trust <KEY> [--host H] [--yes]`

Fetches the host keys of the key's servers with `ssh-keyscan`, shows their fingerprints and, after
you confirm, stores them in `~/.ssh/known_hosts.d/<key>` (or `~/.ssh/known_hosts`). `test` and
`install-key` ask the same on first contact. `--yes` accepts without asking – only when you checked
the fingerprint some other way.

### `keybund which [PATH|HOST]`

Answers “which key is used here?” by asking Git and ssh directly:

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

Without an argument it uses the current directory. Folders are resolved through `git config
--show-origin` (including linked worktrees), hosts through `ssh -G`.

### `keybund clone <URL> [--key KEY] [--dest DIR]`

Clones with the key that has the URL's host – asking if several keys fit, or use `--key` – into
`<Git folder>/<repository name>` (or `--dest`). The key is passed with
`git -c core.sshCommand=… clone`, so it is not stored in the repository; from then on the folder rule
applies.

### `keybund remotes [KEY] [--yes]`

Lists repositories in the Git folders (of one key, or of all) whose remote reaches an account of the
key over `https://` – no SSH key takes part there – and offers to switch them:
`https://github.com/org/app.git` becomes `git@github.com:org/app.git`. This runs
`git remote set-url` in those repositories; other hosts are left alone.

## Configuration files

### `keybund apply [--dry-run] [--yes]`

Computes the generated files from `profiles.toml` and shows a diff of every change. `--dry-run` stops
there; otherwise it asks and writes. `new`, `edit`, `default`, `import` and `archive` apply on their
own; `apply` is for after editing `profiles.toml` by hand, after an update, or when a generated file
was changed outside Keybund.

### `keybund doctor [--fix]`

Runs every check (see [Troubleshooting](troubleshooting.md#doctor-checks)) and exits with `1` if
something needs attention. `--fix` applies the safe fixes: permissions of `~/.ssh` and the keys,
moving the include line to the top, writing pending changes, removing old entries that a key now
covers, and the full-path include for Dolphin.

### `keybund import [--all] [--yes] [--keep-old]`

Takes over `Host` blocks with their own `IdentityFile` from `~/.ssh/config` as keys. Asks per
proposal, or takes all with `--all` (a block whose key file no longer exists is skipped with a note). Afterwards it offers to remove the taken-over blocks (with a
backup); `--keep-old` leaves them.

### `keybund export [FILE] [--force]`

Writes all entries and settings to `FILE` (or to stdout) for another computer. The file contains no
SSH keys, but the names of your servers and accounts, so it is readable only by you.

### `keybund import FILE [--all] [--yes] [--replace]`

Imports such a file, or a plain `profiles.toml`. Shows every entry and asks which ones to import;
`--all` takes the new ones without that question, `--yes` also writes the configuration without
asking. An entry that exists here with other values stays, unless you choose it or pass `--replace`.
Key files that are still missing are listed at the end. See
[Moving to another computer](guides.md#moving-to-another-computer).

### `keybund config [NAME] [VALUE]`

Without arguments it shows all settings; with a name it shows one; with a value it changes it:

| Name | Default | |
|---|---|---|
| `projects-dir` | `~/dev` | parent folder for suggested Git folders (`~/dev/<key>/`) |
| `keys-dir` | `~/.ssh` | where new keys are created |
| `known-hosts-per-profile` | `true` | host keys of each key's servers in `~/.ssh/known_hosts.d/<key>` |
| `absolute-ssh-include` | `false` | include with the full path instead of `~` (Dolphin with libssh < 0.10.2) |

Booleans accept `true`/`false`, `on`/`off`, `1`/`0` (and the German `ja`/`nein`, `an`/`aus`).

```sh
keybund config projects-dir ~/work
```

### `keybund skill` / `keybund skill install [--dir DIR]`

Prints instructions for AI agents, or installs them as a skill for Claude Code in
`~/.claude/skills/keybund/` (below `CLAUDE_CONFIG_DIR` if that is set). `--dir` names the skills folder of
another agent. Run it again after updating Keybund; a file with other content is kept next to it as
`SKILL.md.keybund-backup`. See [Letting an AI agent use Keybund](guides.md#letting-an-ai-agent-use-keybund).

### `keybund uninstall [--restore-backups] [--purge] [--yes]`

Shows and then removes everything Keybund wrote: its generated files and the include lines in
`~/.ssh/config` and `~/.gitconfig`. `--restore-backups` instead restores those two files from the
backups taken before Keybund's first change. `--purge` also deletes `profiles.toml`. Keys are never
deleted.
