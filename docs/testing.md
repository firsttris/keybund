---
description: "The test layers of Keybund: snapshot, integration and command-line tests, a real sshd, the mock backend, Vitest and Playwright."
---

# Testing

Keybund edits the files that decide how you log in everywhere, so mistakes lock people out. Every layer
has tests, and the important ones run against a real `git`, `ssh` and `sshd` on localhost. CI runs all
of them.

```sh
just                # lint + all tests
just test-rust      # cargo test --workspace
just test-frontend  # Vitest with coverage thresholds
just e2e            # Playwright
just coverage       # Rust coverage (cargo-llvm-cov)
```

## The layers

| Layer | What it proves | Where |
|---|---|---|
| **Unit (Rust)** | parsing (`profiles.toml`, `ssh_config`, URLs), validation, include placement, diffing, ssh output, provider data, quoting | next to the code in `crates/*/src/**` |
| **Snapshot** | exact bytes of every generated file: servers, two clients on github.com, signing, an archived key (insta) | `crates/core/src/snapshots/` |
| **Integration (Rust)** | `apply` on a temporary home, resolved by the real `git` (`includeIf`, worktrees, include order) and `ssh -G`; backups, uninstall, import with cleanup, doctor, archive | `crates/core/tests/integration.rs` |
| **Agent** | agent detection with a private `SSH_AUTH_SOCK` | `crates/core/tests/agent.rs` |
| **Real sshd** | a passphrase is asked once, then served by the agent (test and `git`); a wrong key is detected; key install like `ssh-copy-id` | `crates/core/tests/sshd.rs` |
| **CLI integration** | every command on a temporary home, fake `ssh`/`xdg-open` for network; exit codes; no questions without a terminal | `crates/cli/tests/cli.rs` |
| **CLI end-to-end** | the life cycle through the `keybund` binary (clients, default, server, clone, which, doctor, archive) checked with real `git`; a NAS on a throw-away `sshd`: `ssh -G` on alias and IP, `trust`, `install-key` once, `test` pass and fail, `git ls-remote` over the alias, folder rules via symlink, linked worktree and same-prefix sibling | `crates/cli/tests/e2e.rs` |
| **Scenario** | one person with five keys against real `sshd`s: [two companies, private, two servers](#the-scenario-test) | `crates/cli/tests/scenario.rs` |
| **macOS** | the Rust suite on a macOS runner against Apple's `ssh` and `git` (`/usr/bin` first, else the job fails); CLI tests expect `gitdir/i:` and the Keychain options. macOS rendering is also tested on Linux via `Env::platform` | `.github/workflows/ci.yml` (`rust-macos`) |
| **IPC (Tauri)** | commands through Tauri's IPC (mock runtime, real capabilities), JSON in and out | `app/src-tauri/tests/ipc.rs` |
| **Contract** | `bindings.ts` matches the Rust commands; the mock behaves like the core (validation, rendering, errors) | `app/src-tauri/tests/bindings.rs`, `app/src/lib/mock/backend.test.ts` |
| **Unit & component (frontend)** | Vitest + Testing Library, whole pages and flows against the mock; 90 % line coverage required | `app/src/**/*.test.ts(x)` |
| **Translations** | catalogs complete and used, same placeholders, Rust keys present; language detection; an English browser looks for German left anywhere | `crates/core/tests/i18n.rs`, `app/src/lib/i18n.test.ts`, `app/e2e/i18n.spec.ts` |
| **End-to-end (frontend)** | Playwright: every flow in Chromium, desktop and narrow, with layout checks; in CI also WebKit (Tauri's macOS engine; locally `PW_WEBKIT=1`) | `app/e2e/` |

### The scenario test

`scenario.rs` sets up one person with five keys where every connection is real: a GitHub stand-in (an
`sshd` whose `authorized_keys` maps each key to an account that sees only its own repositories), two
server `sshd`s allowing two login tries, and an ssh-agent that before every step holds only the *other*
keys, another account's first.

1. **Without Keybund** plain ssh logs in as the wrong account (“Repository not found”) and the server
   gives up: the setup does catch a mix-up.
2. **With Keybund**: `test` reaches each account; `git clone` in a folder, `keybund clone`, commit, push
   and pull log in as the folder's account with its e-mail; signed private commits verify; one company
   never reaches the other's repositories; outside every folder the private account applies.
3. `trust`, `test`, `ssh`, `git` on both servers, a deploy push from a company folder to the NAS, and
   offboarding one company. Each key lands in the agent after its first use.

Breaking `IdentitiesOnly` (git, `Host` blocks or the test) or `AddKeysToAgent` makes it fail.

## Writing tests

- **Use a temporary home.** Every core function takes an `Env`; `Env::with_home(tempdir)` points it
  at a throw-away directory. Never test against the real `~/.ssh`.
- **Ask the real tools.** Let Git and ssh answer (`git config --show-origin`, `ssh -G` on the generated
  files) instead of comparing strings. Tests needing `ssh`, `sshd` or `git` skip when it is missing.
- **Keep your own config out.** ssh reads `~/.ssh/config` from the passwd entry, not `HOME`: a test
  running the real `ssh` through the binary uses `Sandbox::ssh_shim()` (`-F` with the sandbox's files).
  In core tests `Env::with_home` does the same for `Env::ssh_g` (`-F <home>/.ssh/config`, paths mapped
  back into the test home).
- **Platforms.** Linux/macOS differences go through `Env::platform`, never `cfg!` in rendering, so Linux
  can check macOS files (`Env { platform: Platform::MacOs, ..Env::with_home(dir) }`).
- **Stand-in scripts** (fake `ssh`, `osascript`, opener) are written with `fsutil::write_test_script`
  (core) or `common::write_executable` (CLI), never `fs::write` + `chmod`: a forking test thread can
  keep the file open for writing, and Linux then refuses to run it (“Text file busy”).
- **Snapshots.** A `render.rs` change shows as a snapshot diff; review it, then `just snapshots`.
- **Frontend tests click like a user.** Query by role and label (`getByRole("button", { name:
  "Testen" })`), not CSS classes. Tests run in German; English is covered by `src/lib/i18n.test.ts` and
  `e2e/i18n.spec.ts`.
- **Keep the mock honest.** New backend behaviour gets a contract test in `backend.test.ts` and the same
  behaviour in Rust.

## Manual checks before a release

Only a real desktop shows:

- `ssh <alias>` to a real server and `sftp://<alias>` in Dolphin;
- a push in two client folders with different accounts, and a clone through the helper;
- a key with a passphrase through ksshaskpass;
- `keybund doctor` green on a fresh user account.
