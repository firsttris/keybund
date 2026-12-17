---
title: The right SSH key, automatically
description: >-
  Keybund is an SSH key manager for Linux and macOS: one key per GitHub, GitLab or Bitbucket account,
  per client and per server, the right Git identity per folder. Plain OpenSSH and Git config, no agent.
hide:
  - navigation
  - toc
---

<!-- The page to pass on: what Keybund does, in pictures. Installing and the details are on the
     linked pages; the pictures come from the mock backend's demo data with just screenshots
     (development.md), dark under the plain names, light with "-light". -->

<div class="showcase-hero" markdown>

<p class="showcase-kicker">SSH key manager for Linux and macOS</p>

# The right SSH key, automatically.

<p class="showcase-claim">One key per GitHub, GitLab or Bitbucket account, per client and per server, the
right Git e-mail per folder. Plain OpenSSH and Git config underneath: no agent, no daemon, nothing that has
to keep running.</p>

[Get started](installation.md){ .md-button .md-button--primary } [Source on GitHub](https://github.com/firsttris/keybund){ .md-button }

<p class="showcase-hinweis" markdown>Desktop app and CLI, written in Rust, open source. [All pages at a glance](overview.md)</p>

</div>

<div class="showcase-shot showcase-shot--hero" markdown>
![Keybund app: a key and where it is used – default key for Git, the Git folder ~/dev/privat/, a GitHub account and a server, each with “add key” and “test”](screenshot-key-light.png#only-light){ width="1920" height="1200" }
![Keybund app: a key and where it is used – default key for Git, the Git folder ~/dev/privat/, a GitHub account and a server, each with “add key” and “test”](screenshot-key.png#only-dark){ width="1920" height="1200" }
</div>

<div class="showcase-feature" markdown>
<div markdown>
<span class="showcase-kicker">Keys</span>

## Say where a key belongs, not how

Create an Ed25519 key or take over one from `~/.ssh`, then add a Git folder, a GitHub, GitLab or
Bitbucket account or a server. Keybund writes the `Host` blocks, `includeIf "gitdir:…"` rules and Git
identities, correctly ordered and with `IdentitiesOnly`.

[First steps](getting-started.md)
</div>
<div class="showcase-shot" markdown>
![Keybund overview: what to do, how Keybund works, a card per key](screenshot-home-light.png#only-light){ width="1920" height="1200" loading="lazy" }
![Keybund overview: what to do, how Keybund works, a card per key](screenshot-home.png#only-dark){ width="1920" height="1200" loading="lazy" }
</div>
</div>

<div class="showcase-feature showcase-feature--flip" markdown>
<div markdown>
<span class="showcase-kicker">Connection test</span>

## What ssh really did, in plain words

Connection, host key, offered key, accepted key, logged in as `@account`, step by step from
`ssh -v`, and the fix when something is wrong.

[The key page](app.md#where-is-this-key-used)
</div>
<div class="showcase-shot" markdown>
![Connection test explained step by step: connected to github.com, host key known, key offered and accepted, logged in](screenshot-test-light.png#only-light){ width="1920" height="1200" loading="lazy" }
![Connection test explained step by step: connected to github.com, host key known, key offered and accepted, logged in](screenshot-test.png#only-dark){ width="1920" height="1200" loading="lazy" }
</div>
</div>

<div class="showcase-feature" markdown>
<div markdown>
<span class="showcase-kicker">Which key?</span>

## Asks Git and ssh, instead of guessing

Type a folder or a host: Keybund asks `git config` and `ssh -G` which key, which file and which
identity really apply, and why.

[Which key?](app.md#which-key)
</div>
<div class="showcase-shot" markdown>
![Which key applies in ~/dev/acme/app: key, source file via includeIf, Git identity, IdentitiesOnly, agent](screenshot-which-light.png#only-light){ width="1920" height="1200" loading="lazy" }
![Which key applies in ~/dev/acme/app: key, source file via includeIf, Git identity, IdentitiesOnly, agent](screenshot-which.png#only-dark){ width="1920" height="1200" loading="lazy" }
</div>
</div>

<div class="showcase-feature showcase-feature--flip" markdown>
<div markdown>
<span class="showcase-kicker">Generated config</span>

## Exactly what is written

Every file Keybund writes for a key, line by line: its own files under `~/.ssh/config.d/` and
`~/.config/keybund/`, plus one `Include` line in `~/.ssh/config` and one in `~/.gitconfig`, after a
backup.

[What Keybund writes](generated-files.md)
</div>
<div class="showcase-shot" markdown>
![Generated configuration of a key: its gitconfig with user, sshCommand and signing](screenshot-config-light.png#only-light){ width="1920" height="1200" loading="lazy" }
![Generated configuration of a key: its gitconfig with user, sshCommand and signing](screenshot-config.png#only-dark){ width="1920" height="1200" loading="lazy" }
</div>
</div>

<div class="showcase-feature" markdown>
<div markdown>
<span class="showcase-kicker">Doctor</span>

## Finds the classic traps

A stray `IdentityFile` under `Host *`, `GIT_SSH_COMMAND` in your `.bashrc`, an `Include` in the
wrong place, wrong permissions, the agent: checked, with one-click fixes.

[Troubleshooting](troubleshooting.md)
</div>
<div class="showcase-shot" markdown>
![Doctor: the Include is not at the top of ~/.ssh/config, with a fix button; all other checks fine](screenshot-doctor-light.png#only-light){ width="1920" height="1200" loading="lazy" }
![Doctor: the Include is not at the top of ~/.ssh/config, with a fix button; all other checks fine](screenshot-doctor.png#only-dark){ width="1920" height="1200" loading="lazy" }
</div>
</div>

<div class="showcase-feature showcase-feature--flip" markdown>
<div markdown>
<span class="showcase-kicker">Take over</span>

## Your ~/.ssh/config in one click

Existing `Host` blocks with their own key become keys in Keybund; the key files stay where they
are, and the old entries are removed after a backup if you want.

[Taking over an existing setup](getting-started.md#taking-over-an-existing-setup)
</div>
<div class="showcase-shot" markdown>
![Taking over an existing ~/.ssh/config: two keys found, with name and optional Git folder](screenshot-import-light.png#only-light){ width="1920" height="1200" loading="lazy" }
![Taking over an existing ~/.ssh/config: two keys found, with name and optional Git folder](screenshot-import.png#only-dark){ width="1920" height="1200" loading="lazy" }
</div>
</div>

<div class="showcase-center" markdown>

<span class="showcase-kicker">Common setups</span>

## Made for more than one key

</div>

<div class="showcase-cards" markdown>
<div markdown>
**Two GitHub accounts**

Private and work on one computer, by folder or by alias, with the normal `git@github.com:…` URL.
[Guide](guides.md#two-github-accounts-on-one-computer)
</div>
<div markdown>
**One identity per client**

The client's key and e-mail in its folder; archive it all when the project ends.
[Guide](guides.md#a-different-git-e-mail-per-client)
</div>
<div markdown>
**Servers and NAS**

`ssh nas`, `scp`, `rsync` and `sftp://nas` in Dolphin use the right key; “add key” works like
`ssh-copy-id`. [Guide](guides.md#a-server-a-nas-or-a-raspberry-pi)
</div>
<div markdown>
**Signed commits**

Sign with the SSH key per folder, with an allowed-signers file for local verification.
[Guide](guides.md#signing-commits-with-your-ssh-key)
</div>
</div>

<div class="showcase-center" markdown>

## And why Keybund?

<p class="showcase-claim">It writes the config you would write by hand, and then gets out of the way.</p>

</div>

<div class="showcase-cards showcase-cards--sechs" markdown>
<div markdown>
**Works without Keybund**

Standard OpenSSH and Git configuration: close Keybund, or remove it, and everything keeps working.
</div>
<div markdown>
**Your config stays yours**

One include line each in `~/.ssh/config` and `~/.gitconfig`; `keybund uninstall` takes it all back.
</div>
<div markdown>
**Safe by default**

Private keys are never read, host keys are confirmed by fingerprint. [Security](security.md)
</div>
<div markdown>
**No network of its own**

No account, no token, no cloud; “add key” opens the provider's page in your browser.
</div>
<div markdown>
**App and CLI**

Everything also as `keybund …`, scriptable with `--yes` and exit codes. [Command line](command-line.md)
</div>
<div markdown>
**Open source**

GPL-3.0, English and German, light and dark. [Development](development.md)
</div>
</div>

<div class="showcase-hero" markdown>

## Your keys. <span class="showcase-akzent">Always the right one.</span>

<p class="showcase-claim">AppImage and .deb for Linux, a .dmg for macOS, and the CLI as a single binary
from the latest release:</p>

```sh
chmod +x Keybund_*_amd64.AppImage && ./Keybund_*_amd64.AppImage
```

[Install](installation.md){ .md-button .md-button--primary } [Latest release](https://github.com/firsttris/keybund/releases/latest){ .md-button }

</div>
