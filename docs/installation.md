---
description: "Install Keybund on Linux or macOS: AppImage, .deb, .dmg, the command-line binary or from source, the requirements and how to uninstall."
---

# Installation

Get the desktop app (AppImage or `.deb` for Linux, `.dmg` for macOS), the command-line tool
`keybund`, or both – they work on the same data. All files and a `SHA256SUMS` file are on the
[releases page](https://github.com/firsttris/keybund/releases/latest).

## Requirements

| | Needed for |
|---|---|
| Linux, x86_64 or ARM64 | built on Ubuntu 22.04: it and anything newer (Fedora, Bazzite, Arch, Debian 12, openSUSE …) |
| macOS 11 or newer | Apple Silicon and Intel in one app; uses Apple's `ssh` and `git` (Xcode Command Line Tools) |
| OpenSSH client (`ssh`, `ssh-keygen`, `ssh-keyscan`) | creating keys, connection tests, host keys |
| `git` | Git folders, “which key?”, cloning |
| `ssh-agent` | optional, recommended: unlocks a key with a passphrase once per session (most desktops start one) |
| `ksshaskpass` or another `ssh-askpass` | Linux, optional: password and passphrase dialogs in the app (macOS: built in) |
| `wl-copy`, `xclip` or `xsel` | Linux, optional, CLI only: `keybund copy` to the clipboard (the app and macOS need nothing) |

The doctor (`keybund doctor` or **Doctor** in the app) tells you if something is missing.

## Desktop app

=== "AppImage (any distribution)"

    ```sh
    chmod +x Keybund_*_amd64.AppImage
    ./Keybund_*_amd64.AppImage
    ```

    On ARM64 the file is called `Keybund_*_aarch64.AppImage`.

    For a menu entry, move the AppImage to `~/.local/bin/Keybund.AppImage` and copy
    [`packaging/keybund.desktop`](https://github.com/firsttris/keybund/blob/main/packaging/keybund.desktop)
    to `~/.local/share/applications/` (replace `@BIN_DIR@` with `~/.local/bin`), or use an AppImage
    manager such as Gear Lever.

=== "Debian, Ubuntu (.deb)"

    ```sh
    sudo apt install ./Keybund_*_amd64.deb   # ARM64: Keybund_*_arm64.deb
    ```

    The app then shows up in the application menu as **Keybund**.

=== "macOS (.dmg)"

    Open `Keybund_*_universal.dmg` and drag **Keybund** into **Applications**.

    The app is not notarized by Apple yet, so macOS refuses the first start. Allow it under
    **System Settings → Privacy & Security → Open Anyway** (on macOS 14 and older also:
    right-click the app → **Open**), or remove the download mark:

    ```sh
    xattr -dr com.apple.quarantine /Applications/Keybund.app
    ```

    git and ssh come with the Xcode Command Line Tools; macOS offers to install them when `git`
    first runs (or: `xcode-select --install`).

## Command line

```sh
tar -xzf keybund-cli-*-x86_64-linux.tar.gz        # ARM64: …-aarch64-linux, macOS: …-universal-macos
install -m 755 keybund ~/.local/bin/keybund
keybund --version
keybund doctor
```

- `~/.local/bin` must be in your `PATH`. Most distributions have it; on macOS add
  `export PATH="$HOME/.local/bin:$PATH"` to `~/.zshrc`, or install to `/usr/local/bin`.
- On macOS, remove the download mark: `xattr -d com.apple.quarantine ~/.local/bin/keybund`.
- The CLI needs only `ssh` and `git`. All commands: [Command line](command-line.md).

## Building from source

You need Rust (stable), [Bun](https://bun.sh), `just` and the WebKitGTK development files for Tauri.
On Fedora, Bazzite or any other immutable system, a toolbox keeps the host clean:

```sh
git clone https://github.com/firsttris/keybund.git && cd keybund
packaging/toolbox.sh            # once: a Fedora toolbox with webkit2gtk, Rust, Bun, just
toolbox enter keybund-dev
just setup                      # frontend dependencies
just install                    # builds CLI and AppImage, installs both to ~/.local/bin with a menu entry
```

- **Debian, Ubuntu:** install `libwebkit2gtk-4.1-dev libgtk-3-dev librsvg2-dev libayatana-appindicator3-dev`
  and `build-essential`, then run `just setup && just install`.
- **macOS:** install the Xcode Command Line Tools, Rust, Bun and `just`, then run `just setup` and
  `cd app && bun run tauri build --bundles app`. The app is in
  `target/release/bundle/macos/Keybund.app`.

More in [Development](development.md).

## Updating

Download the new AppImage, `.deb`, `.dmg` or CLI and replace the old one. Your data in
`~/.config/keybund/profiles.toml` stays. Then:

1. Open the app once (it shows pending changes) or run `keybund apply`, so the generated files
   follow the new version.
2. If you installed the [skill for AI agents](guides.md#letting-an-ai-agent-use-keybund), run
   `keybund skill install` again.

To see new releases on the overview, turn on **Settings → About Keybund → Tell me about new
versions**. It is off by default: Keybund makes no connection you did not ask for.

## Uninstalling

Take back everything Keybund wrote **before** you delete the program:

=== "App"

    **Settings → Advanced → Remove Keybund** shows what will be removed. You can also restore
    `~/.ssh/config` and `~/.gitconfig` from the backups taken before Keybund's first change, and
    delete Keybund's list of keys.

=== "CLI"

    ```sh
    keybund uninstall                    # removes generated files and the two Include lines
    keybund uninstall --restore-backups  # instead restores ~/.ssh/config and ~/.gitconfig from the backups
    keybund uninstall --purge            # also deletes ~/.config/keybund/profiles.toml
    ```

Your keys are never deleted, including archived ones in `~/.ssh/archive/`. Then remove the AppImage
(or `sudo apt remove keybund`) and the CLI binary. From source, `just uninstall` removes the binaries
and the menu entry.
