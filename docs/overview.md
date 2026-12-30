---
description: "All pages of the Keybund documentation at a glance: installation, first steps, the app, command line, troubleshooting and how it works."
---

# Keybund documentation

Keybund gives every Git folder, GitHub, GitLab or Bitbucket account and server its own SSH key, so
`git` and `ssh` pick the right one – without Keybund running.

It runs on Linux (KDE, GNOME and others, X11 and Wayland) and macOS 11 or newer, not yet on Windows.
The app speaks English and German (it follows the system language), the CLI English.

Also as a website with search: **https://firsttris.github.io/keybund/**

![A key in Keybund: where it is used – default for Git, a Git folder, a GitHub account and a server](screenshot-key.png)

| | |
|---|---|
| [Installation](installation.md) | AppImage, .deb, the CLI binary, building from source, uninstalling |
| [First steps](getting-started.md) | your first key, GitHub, a Git folder, a server, taking over `~/.ssh/config` |
| [Common setups](guides.md) | two GitHub accounts, an e-mail per client, servers and NAS, signed commits, cloning |
| [The app](app.md) | every page of the desktop app |
| [Command line](command-line.md) | every `keybund` command and option, exit codes, scripting |
| [Configuration](configuration.md) | `profiles.toml` field by field, settings, validation rules |
| [Troubleshooting](troubleshooting.md) | every doctor check, typical errors and what to do |
| [FAQ](faq.md) | short answers to common questions |
| [What Keybund writes](generated-files.md) | how it works: each generated file, the includes, backups |
| [Security and host keys](security.md) | private keys, passphrases, host keys, file permissions |
| [Architecture](architecture.md) | from `profiles.toml` to the files, design decisions |
| [Modules](modules.md) | where the code lives |
| [Development](development.md) | setup, `just` recipes, mock backend, releases |
| [Testing](testing.md) | from snapshot tests to a real `sshd` and Playwright |
| [Review 2026-10](review-2026-10.md) | the code review: fixed and open |
