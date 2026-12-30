---
description: "Set up, build, change and release Keybund: toolbox, just recipes, generated bindings, mock backend, translations and screenshots."
---

# Development

Build, change and release Keybund. Code map: [Modules](modules.md); test layers: [Testing](testing.md).

## Setup

You need Rust (stable, 1.89 or newer), [Bun](https://bun.sh) (version: `packageManager` in
`app/package.json`), [`just`](https://github.com/casey/just), OpenSSH, Git and, for the desktop app, the
WebKitGTK development files.

=== "Fedora, Bazzite (toolbox)"

    A toolbox keeps the host system clean – the recommended way on immutable systems:

    ```sh
    packaging/toolbox.sh          # once: toolbox "keybund-dev" with webkit2gtk, Rust, Bun, just
    toolbox enter keybund-dev
    just setup                    # bun install in app/
    ```

=== "Debian, Ubuntu"

    ```sh
    sudo apt install build-essential libwebkit2gtk-4.1-dev libgtk-3-dev librsvg2-dev \
      libayatana-appindicator3-dev openssh-client git
    curl -sSf https://sh.rustup.rs | sh
    # the Bun of packageManager in app/package.json
    curl -fsSL https://bun.sh/install | bash -s "bun-v$(sed -n 's/.*"packageManager": *"bun@\([0-9][^"]*\)".*/\1/p' app/package.json)"
    cargo install just
    just setup
    ```

## Everyday commands

```sh
just dev            # the desktop app with hot reload (Tauri + Vite)
just dev-mock       # only the frontend in the browser, against the in-memory mock backend
just                # lint + every test (what CI runs)
just lint           # cargo fmt --check, clippy -D warnings, Biome, tsc
just format         # cargo fmt and Biome (format, organize imports, safe fixes)
just test-rust      # Rust unit, snapshot, integration and CLI end-to-end tests
just test-frontend  # Vitest with coverage thresholds
just e2e            # Playwright against the mock backend
just coverage       # Rust coverage report (cargo-llvm-cov)
just bindings       # regenerate app/src/lib/bindings.ts after changing a Tauri command
just snapshots      # accept changed render snapshots (after reviewing them)
just screenshots    # retake the pictures in docs/
just docs           # serve this documentation on http://127.0.0.1:4321/keybund/
just build          # release builds of CLI and AppImage
just install        # build and install to ~/.local/bin with a menu entry
```

Try the CLI against a throw-away home without touching your real configuration:

```sh
HOME=$(mktemp -d) cargo run -p keybund-cli -- doctor
```

## Making changes

### A change in the core

1. Change the module in `crates/core/src/`, with unit tests in the same file.
2. If generated files change, run `cargo test -p keybund-core render`, review the snapshots in
   `crates/core/src/snapshots/` and accept them with `just snapshots`.
3. If behaviour the app relies on changes, mirror it in `app/src/lib/mock/`; its contract tests
   (`backend.test.ts`) and the end-to-end tests must describe the real backend.

### A new or changed Tauri command

1. Implement the logic in `app/src-tauri/src/api.rs` (testable without Tauri).
2. Add a thin wrapper in `commands.rs` and register it in the `keybund_commands!` list in `lib.rs`.
3. `just bindings` regenerates `app/src/lib/bindings.ts`; the `bindings` test fails until you do.
4. Add the command to the mock backend, a hook in `lib/queries.ts`, and use it in a page.

### A change in the UI

Run `just dev-mock` and open http://localhost:1420: the full app against demo data, with hot reload.

- Every text is a message in both languages ([Translations](#translations)). Keep it short and plain;
  users are not ssh experts.
- Components come from shadcn/ui (zinc theme). Colours are tokens in `src/styles.css` (`:root` light,
  `:root.dark` dark); a colour outside them needs both variants (`text-red-700 dark:text-red-300`).
- `public/theme.js` sets the class before the first paint, `src/lib/theme.ts` keeps it up to date.
- After a visible change, `just screenshots` updates the documentation pictures.

### The mock backend

`app/src/lib/mock/` implements every Tauri command in memory and validates like the core
(`store::validate`). It is used outside Tauri: `just dev-mock`, Vitest, Playwright, the screenshots.
Its seed data (`seedState()`) is the demo in the pictures; `window.__keybundMock.state` in the browser
console shows and changes it. Switches for error paths:

| Switch | Effect |
|---|---|
| `latency` | delays slow commands, also `update_profile`, `add_host`, `host_key_check` |
| `configError` | every command fails like a broken `profiles.toml` |
| `applyError` | the profile is saved, the configs are not written |
| `hostKeyError` | `host_key_check` fails with that error kind |

## Documentation and screenshots

- `website/` turns `docs/` into [firsttris.github.io/keybund](https://firsttris.github.io/keybund/)
  with Astro Starlight (`@speicherstadt/docs`). Locally: `just docs`.
- `.github/workflows/docs.yml` builds and checks the site on pull requests and pushes to `main` that
  touch `docs/`, `website/` or the workflow; only `main` publishes. In `website/`, `bun run build`,
  `typecheck` and `check:dist` must pass (no broken links or anchors).
- A new page needs a `description:` in its front matter and an entry in `website/src/nav.ts`. The
  start page (`index.md`) and `overview.md` also exist in German (`docs/de/`); change both together.
- `scripts/screenshots.sh` (build, `vite preview`, `app/scripts/screenshots.mjs` with Playwright) takes
  the pictures in `docs/` from the mock's demo data with a fixed clock, so an unchanged page gives an
  identical picture. Each page is taken dark (`screenshot-*.png`) and light (`screenshot-*-light.png`).
  **Actions → Update screenshots → Run workflow** does it in the official Playwright image and commits
  what changed.
- README, documentation (start page and overview also German) and screenshots are in English; the app
  is English and German, the CLI English only.

## Translations

All texts live in **`app/messages/de.json`** and **`app/messages/en.json`**
([inlang message format](https://inlang.com/m/reootnfj/plugin-inlang-messageFormat)).
[Paraglide JS](https://inlang.com/m/gerre34r/library-inlang-paraglideJs) compiles them into
`app/src/paraglide` (not committed; `bun run i18n` or any Vite run).

- **Frontend**: `m.settings_language()`, `m.home_connected({ when })`. Plurals are message variants on
  the input `n`; `rich(m.key, { name: <b>…</b> })` puts elements into a text.
- **Rust** sends messages, never text: `msg!("doctor_sshDir_bad", mode = "755")` builds
  `Msg { key, args }`; an argument can be another message (`.nested("field", msg!("field_alias"))`).
  The frontend renders it with `t(msg)`, the CLI through `Display` (catalogs embedded in the binary).
  Messages used from Rust must be plain strings with `{placeholders}`, no plural variants.
- **Language**: the setting (localStorage `keybund_lang`) or the system, German for `de-*`, English
  otherwise.
- **Tests**: Vitest (`src/test/setup.ts`) and Playwright (`playwright.config.ts`) read German.
  `crates/core/tests/i18n.rs` and `src/lib/i18n.test.ts` fail on a key missing in one language, different
  placeholders, an unused message or an unknown key in Rust; `e2e/i18n.spec.ts` looks for German left in
  the English app.

**Add a text:** key in both catalogs (`area_name`, e.g. `settings_languageHint`), use it, run
`bun run test` in `app/`.

**Add a language:** add it to `locales` in `app/project.inlang/settings.json`, create
`app/messages/<lang>.json` with every key, extend `LANGS` and `systemLang()` in `src/lib/i18n.ts` and
`Lang` in `crates/core/src/i18n.rs`.

## Continuous integration

`.github/workflows/ci.yml` runs on pushes to `main` and on pull requests ready for review (not drafts,
not Markdown or `docs/` only):

| Job | What |
|---|---|
| Rust | `cargo fmt --check`, `clippy -D warnings`, `cargo test --workspace` (with a real `sshd`) |
| Rust macOS | `clippy` and `cargo test --workspace` on a macOS runner, with Apple's `ssh` and `git` from `/usr/bin` first on `PATH` |
| Rust coverage | `cargo llvm-cov`; core and CLI must stay above 85 % of lines |
| Frontend | Biome (`biome check`), `tsc -b`, Vitest with coverage thresholds (90 % lines), `vite build` |
| Playwright | every flow in Chromium (desktop and narrow) and in WebKit, in the official Playwright image of the version in `app/bun.lock`, run with `bun --bun playwright test` |

## Releases

The version lives only in `Cargo.toml` (`[workspace.package]`); `app/package.json` follows it, and the
Tauri app takes it from Cargo. A release starts only from a tag `vX.Y.Z`:

1. **Actions → Bump version → Run workflow** and choose `patch`, `minor` or `major`. The workflow
   raises the version, commits `Release vX.Y.Z` to `main`, tags it and starts `release.yml`.
2. `release.yml` runs the complete CI (`ci.yml` via `workflow_call`) unless `main`'s CI already passed
   for the code, then builds:
   - CLI, AppImage and `.deb` for x86_64 and ARM64 on Ubuntu 22.04 (old enough glibc);
   - a universal `.dmg` and CLI (Apple Silicon + Intel), smoke-tested: both architectures, CLI runs,
     app starts with a throw-away home and keeps running.
3. The GitHub release, with notes and `SHA256SUMS`, appears once the Linux files are built; the macOS
   files follow. A version with `-` (`0.2.0-rc.1`) becomes a pre-release.

> [!NOTE]
> Without a macOS runner (the job is cancelled after 15 minutes without a step), `retry-macos.yml`
> starts it again, up to three times; after that use **Re-run failed jobs**. `release.yml` starts it
> itself for runs from "Bump version", because GitHub starts no `workflow_run` for those.

### Homebrew and AUR

`packaging/packages.sh` fills `packaging/homebrew/` and `packaging/aur/` with a release's version and
checksums; `release.yml` keeps the result as the artifact **packages**. Publishing is manual and needs
accounts of its own:

- **Homebrew**: a repository `homebrew-keybund`, with the contents of `homebrew/` copied into it. Then
  `brew install firsttris/keybund/keybund` installs the CLI and `brew install --cask
  firsttris/keybund/keybund-app` the Mac app.
- **AUR**: `git clone ssh://aur@aur.archlinux.org/keybund-bin.git`, copy `PKGBUILD` and `.SRCINFO`, commit, push.

There is no **Flatpak**, on purpose: in the sandbox Keybund would see its own ssh and Git without the
system's configuration and agent helpers, and running the real ones via `flatpak-spawn --host`
(`--talk-name=org.freedesktop.Flatpak`) amounts to no sandbox.

### Notarizing the Mac app

Needs a paid Apple Developer account. With these repository secrets `release.yml` signs with the
Developer ID and has Apple notarize; without them the app is ad-hoc signed:

| Secret | |
|---|---|
| `APPLE_CERTIFICATE` | the “Developer ID Application” certificate with its key as `.p12`, base64 (`base64 -i cert.p12`) |
| `APPLE_CERTIFICATE_PASSWORD` | the password of the `.p12` |
| `APPLE_SIGNING_IDENTITY` | e.g. `Developer ID Application: Name (TEAMID)` |
| `APPLE_ID`, `APPLE_PASSWORD`, `APPLE_TEAM_ID` | the Apple account, an app-specific password for it, the team |

Afterwards the Gatekeeper steps in [Installation](installation.md) can go.

### By hand

Set the version in `Cargo.toml` and `app/package.json`, run `cargo check` (updates `Cargo.lock`),
commit, then `git tag v0.2.0 && git push --follow-tags`. If tag and `Cargo.toml` disagree, the release
stops. Run by hand on a branch, `release.yml` only builds, useful to try the packaging.

### Metadata

- `packaging/appimage/Keybund.appdata.xml` ships as `usr/share/metainfo/Keybund.appdata.xml`
  (`bundle.linux.appimage.files`). The [AppImage catalog](https://appimage.github.io/) takes description,
  screenshots and links from it, so update it with the README's intro.
- The desktop entry of AppImage, .deb and .rpm is `app/src-tauri/linux/keybund.desktop`
  (`desktopTemplate`; the AppImage takes the .deb's): menus and the catalog sort and find Keybund by its
  category and keywords.

### Manual Mac check

Before a release, do the [manual checks](testing.md#manual-checks-before-a-release). On a Mac, when one
is at hand: open the `.dmg` (Gatekeeper's “Open Anyway”), test a server with a key that has a passphrase
(Keybund asks), restart, test again – the Keychain answers without a dialog.

The shared workflows (`bump-version.yml`, `github-release.yml`, `screenshots.yml`,
`tested-on-main.yml`) and the `apt-install` action (caches Ubuntu packages) come from [firsttris/workflows](https://github.com/firsttris/workflows) (`@v1`).

## Conventions

- Rust: `cargo fmt` (`rustfmt.toml`), clippy clean with `-D warnings`, errors through the core's `Error`
  with a `kind`, no `unwrap` on user data.
- TypeScript: [Biome](https://biomejs.dev/) formats and lints (`app/biome.json`); `just format` before a
  commit. Switch a rule off only with a `biome-ignore` comment saying why.
- Comments explain *why* (an ssh or Git rule, a pitfall), not what the next line does.
- Every bug fix comes with a test that fails without it.
- No new runtime dependencies on the user's system beyond OpenSSH and Git.

## License

Keybund is licensed under the GPL-3.0 (`LICENSE`), with an additional term under section 7(b) and
the commercial license described in `NOTICE`. By contributing you agree that your contribution is
licensed the same way.
