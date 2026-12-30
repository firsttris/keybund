---
description: "Where the code of Keybund lives: every module of the core library, the command-line tool, the Tauri backend and the React frontend."
---

# Modules

A map of the code; the big picture is in [Architecture](architecture.md).

```text
crates/core/        keybund-core – all logic, no UI
crates/cli/         keybund – the command-line tool
app/src-tauri/      keybund-app – the Tauri backend of the desktop app
app/src/            the React frontend
packaging/          desktop entry, Fedora toolbox setup
scripts/            screenshots for README and documentation
docs/               this documentation
```

## `keybund-core` (`crates/core`)

Every public function takes an `Env`, so tests can use a temporary home.

### Data and storage

| Module | Responsibility |
|---|---|
| `model` | `Config` (keys and settings), `Profile` (a key and where it is used), `KeyRef`, `GitIdentity`, `HostEntry`, `Provider`, `Settings`. `HostEntry::ssh_patterns` decides a host's `Host` patterns. |
| `env` | `Env`: home, `~/.config/keybund` (respects `XDG_CONFIG_HOME`), login shell and every path (`ssh_config()`, `index_gitconfig()`, `profile_gitconfig(id)`, …); `expand`/`contract` for `~`. |
| `store` | Loads, validates and saves `profiles.toml` (`[[profile]]`, `[[profile.host]]`): all [validation rules](configuration.md#validation), unknown fields kept, `slugify` for IDs, folders normalised (symlinks, trailing `/`). |
| `error` | One `Error` enum with a stable `kind()` per variant and its text as a message key (`Error::msg`). |
| `i18n` | `Msg { key, args }` (arguments may be messages), the `msg!` macro, rendering from `app/messages/{de,en}.json` for the CLI (`Display`). |
| `history` | Last connection test per host in `last-tests.json` (app and CLI); a key's summary is its failing host, else its latest test. |

### Generating and writing configuration

| Module | Responsibility |
|---|---|
| `render` | Pure `Config` → contents: `ssh_config` (`keybund.conf`), `index_gitconfig`, `profile_gitconfig`, `allowed_signers`, include line, `git_value` quoting; snapshot-tested. |
| `apply` | `plan` (compare with disk, diffs), `apply` (re-check, backups, atomic writes, deletions), `ensure_ssh_include` (first directive), `ensure_git_include` (last entry). |
| `uninstall` | Removes the includes (`without_ssh_include`, `without_git_include`), generated files and optionally `profiles.toml`, or restores backups; previewed as a `Plan`. |
| `fsutil` *(private)* | Atomic writes (permissions kept, through symlinks), backups, directories with modes. |
| `process` *(private)* | External programs with clear errors (`tool_missing`, `tool_failed`), shell quoting. |

### Keys and hosts

| Module | Responsibility |
|---|---|
| `keygen` | Ed25519 keys via `ssh-keygen` (passphrase through an askpass helper), public keys, fingerprints, key age, scanning `~/.ssh`. Never reads a private key. |
| `keyinstall` | Adds a public key to `authorized_keys` like `ssh-copy-id`: idempotent remote script, login through whatever already works, `SSH_ASKPASS` for the app. |
| `hostkeys` | Pinned keys of GitHub, GitLab.com and Bitbucket, `ssh-keyscan` and fingerprints, known_hosts per key, `check` before a connection, `trust` after confirmation. |
| `provider` | Display name, default hostname, `git` user, detection from a hostname, URLs to add and manage keys. |
| `probe` | Connection test: `ssh -T -v` with only the key, the output turned into a result and step-by-step explanation, and the check *which* key the server accepted. |

### Insight and tools

| Module | Responsibility |
|---|---|
| `which` | “Which key?”: folders via `git config --show-origin` (worktrees via `git rev-parse --absolute-git-dir`), hosts via `ssh -G`, agent status, notes. |
| `doctor` | All [health checks](troubleshooting.md#doctor-checks) and their fixes (`Fix::Permissions`, `MoveSshInclude`, `Apply`, `CleanupSshConfig`, `AbsoluteSshInclude`), including the libssh version check for Dolphin. |
| `remotes` | Finds HTTPS remotes (no SSH key involved) in a repository or all of a key's Git folders, and switches them to ssh. |
| `gitenv` | Finds `GIT_SSH_COMMAND` and `GIT_CONFIG_GLOBAL` in the process, shell config files and the login shell (answer cached until a config file changes or a minute passed); reads the global Git identity. |
| `import` | Parses `~/.ssh/config` into `Host` blocks, proposes and imports keys, removes migrated blocks (keeping those with extra directives). |
| `clone` | Checks repository URLs, finds the keys for a host and the target folder, `git -c core.sshCommand=… clone --`. |
| `passphrase` | Sets, changes and removes passphrases, answering `ssh-keygen` through an askpass script. |
| `update` | Newer release? Only when switched on; `git ls-remote` of the tags. |
| `rotate` | Replaces a key: new one next to the old (`next_key`), tests kept apart, then the switch. |
| `archive` | Archives a key pair and its known_hosts file to `~/.ssh/archive/`, restores or deletes it for good; validated before anything moves. |
| `transfer` | Export/import for another computer: `profiles.toml` with a version line, compared with what is here; entries may arrive before their key files. |
| `desktop` | Opens a URL, a server in the terminal (`ssh`) or file manager (`sftp://`) from CLI, AppImage or toolbox: cleaned environment, `flatpak-spawn --host`, `xdg-open`, `gio open`, `xdg-terminal-exec`. |

## `keybund` CLI (`crates/cli`)

| File | Responsibility |
|---|---|
| `main.rs` | `clap` definition and dispatch. Errors end with exit code 2. |
| `commands/` | One function per command, a file per topic (`new.rs`, `edit.rs`, `list.rs`, `connect.rs`, `host_key.rs`, `setup.rs`, `repo.rs`, `remotes.rs`, `import.rs`, `transfer.rs`, `passphrase.rs`, `rotate.rs`; helpers in `mod.rs`): asks missing questions (`dialoguer`), calls the core, prints results and diffs, sets the exit code. Refuses to ask without a terminal. |
| `skill.rs`, `skill/SKILL.md` | Instructions for AI agents, compiled into the binary, and their installation. A test parses every example with `clap`. |
| `ui.rs` | Output: headings, rows, success/warning/error lines, hints. |
| `system.rs` | Clipboard (`wl-copy`, `xclip`, `xsel`) and browser access for the CLI. |

## Tauri backend (`app/src-tauri`)

| File | Responsibility |
|---|---|
| `lib.rs` | Plugins (clipboard, dialog), app state, command registry (`keybund_commands!`), bindings export. |
| `commands.rs` | `#[tauri::command]` wrappers: `Env` from `AppState`, work in `spawn_blocking`. |
| `api.rs` | App logic, testable without Tauri: view models (`ProfilesView`, `ProfileView`), `save_and_apply`, the write lock `writing()`, new key with first use, imports, generated config, settings. |
| `main.rs` | Entry point. |
| `tests/ipc.rs` | Calls commands through Tauri's IPC (mock runtime) with JSON. |
| `tests/bindings.rs` | Fails when `app/src/lib/bindings.ts` is out of date; `UPDATE_BINDINGS=1` rewrites it. |

## Frontend (`app/src`)

| Path | Responsibility |
|---|---|
| `main.tsx` | Starts React; outside Tauri installs the mock backend first. |
| `app.tsx`, `router.tsx` | Query client, toaster, router (hash history). Routes: `/`, `/profile/$id`, `/new`, `/which`, `/clone`, `/doctor`, `/ssh-keys`, `/import`, `/transfer`, `/settings`, `/apply`, `/uninstall`. |
| `routes/home.tsx` | Overview: to-do list, “how it works”, key cards. |
| `routes/profile.tsx` | Key page: header and tabs. Cards in `components/key/`: uses with rows and forms, connection tests, “add key”, key card, identity and signing, archiving, generated config. |
| `routes/new-key.tsx` | The new-key form. |
| `routes/which.tsx`, `clone.tsx`, `doctor.tsx`, `ssh-keys.tsx`, `import.tsx`, `settings.tsx`, `transfer.tsx`, `apply.tsx`, `uninstall.tsx` | The tool pages. |
| `components/` | Sidebar, app shell, forms for a host and a key name, open-server buttons, status line, doctor panel, diff view, test details, host key dialog, “how it works”; `components/ui/` has the shadcn/ui primitives. |
| `lib/bindings.ts` | Generated by tauri-specta. Do not edit. |
| `lib/api.ts` | Unwraps command results, throws `ApiError` with the backend's `kind` and translated message. |
| `lib/i18n.ts` | Language (system or setting), `setLang`, `t()` for backend messages, `rich()` for elements, `localeOf()` for dates. |
| `messages/{de,en}.json` | Every text of app and Rust messages, compiled by Paraglide to `src/paraglide`. |
| `lib/queries.ts` | TanStack Query hooks; mutations run in one scope and invalidate all queries. |
| `lib/host-keys.ts` | Host key confirmation before a test or key installation. |
| `lib/categories.ts`, `lib/utils.ts` | What a key is used for, labels, colours, dates, plurals, slug. |
| `lib/open.ts`, `lib/tauri.ts` | Opening links (copyable fallback), folder picker. |
| `lib/mock/` | In-memory backend for preview and tests: `backend.ts` dispatches, `commands-*.ts` implement the commands, `state.ts` holds demo data, `render.ts`, `ssh-config.ts`, `validate.ts`, `doctor.ts`, `which.ts`, `remotes.ts`, `transfer.ts` mirror core modules; `install.ts` routes Tauri's IPC to it. |
| `test/` | Vitest setup, render helper with router and query client. |

## How a click travels

Adding a Git folder on a key page:

1. `components/key/folder-form.tsx` calls `useUpdateProfile(id)` from `lib/queries.ts` with an updater
   `(current) => ({ ...current, folders: [...current.folders, "~/dev/acme/"] })`.
2. The mutation fetches the current profiles, applies the updater and calls `api.updateProfile`,
   which goes through `lib/bindings.ts` to the Tauri command `update_profile`.
3. `commands.rs` runs `api::update_profile` on a blocking thread. It takes the write lock, loads
   `profiles.toml`, normalises the folder, replaces the profile and calls `save_and_apply`.
4. `store::save` validates (nested folders? glob characters?) and writes `profiles.toml`;
   `apply::apply_config` renders, plans and writes `index.gitconfig` and `acme.gitconfig`.
5. The frontend invalidates all queries, updating key page, sidebar and status line, and shows a
   “Saved” toast. A validation error comes back with `kind` and message and is shown.
