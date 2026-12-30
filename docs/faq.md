---
description: "Short answers about Keybund: two GitHub accounts, a Git e-mail per folder, passphrases, the agent, IDEs, Flatpak, moving computers."
---

# FAQ

## How do I use two GitHub accounts on the same computer?

One key per account, each with its own Git folder (`~/dev/private/`, `~/dev/work/`): Keybund writes an
`includeIf "gitdir:…"` with that key's `core.sshCommand`, and you keep the normal `git@github.com:…`
URL. Or give an account an alias and use `git@github-work:org/repo.git`. Step by step:
[Two GitHub accounts on one computer](guides.md#two-github-accounts-on-one-computer).

## How do I use a different Git e-mail per folder or client?

Set the e-mail (and optionally the name) under **Git identity** on the key's page. It applies in that
key's Git folders; elsewhere `~/.gitconfig` stays. See
[A different Git e-mail per client](guides.md#a-different-git-e-mail-per-client).

## Does Keybund have to keep running?

No. It writes standard OpenSSH and Git configuration, which ssh and Git read on their own – in the
terminal, the IDE, Dolphin, cron jobs.

## Does Keybund replace ssh-agent, or upload my keys anywhere?

No and no. It has no agent, daemon or protocol of its own, never reads private keys, and makes no
network connections except those you trigger with OpenSSH and Git (checking for new versions is
optional and off). You add the public key to GitHub, GitLab or Bitbucket yourself; Keybund copies it
and opens the page.

## Which key type does Keybund create? Do I need RSA?

Ed25519: short, fast, secure, and accepted by GitHub, GitLab, Bitbucket and every OpenSSH server of the
last ten years. RSA only if a very old server requires it; you can still take over an existing RSA or
ECDSA key (**Use an existing key**).

## What happens to my existing `~/.ssh/config` and `~/.gitconfig`?

After a backup, each gets one include line: at the top of `~/.ssh/config`, at the end of
`~/.gitconfig`. Everything else stays. `Host` blocks with their own key can be taken over, and removing
them afterwards is offered (and recommended), again with a backup.
Details: [What Keybund writes](generated-files.md).

## Can I go back?

Yes: **Settings → Advanced → Remove Keybund** or `keybund uninstall` removes every generated file and
both include lines, optionally restoring the two files from their backups. Your keys stay.

## Can I edit the generated files?

No: the next change overwrites them (hence the “Managed by Keybund” header). Put your own settings into
`~/.ssh/config` and `~/.gitconfig`, per-key settings into `profiles.toml`.

## Why does Keybund not write `Host github.com`?

A `Host github.com` block with an `IdentityFile` adds that key to *every* GitHub connection – the classic
cause of “pushed with the wrong account”. Keybund picks the key per folder through `core.sshCommand`
and writes `Host` blocks for Git providers only with an alias (`Host github-work`).

## Does it work with GitLab self-hosted, Gitea, Forgejo, Azure DevOps?

- **Self-hosted GitLab:** yes, as a GitLab account with its hostname.
- **Gitea, Forgejo and others:** add the host as a **Server**. Folder rules, aliases and tests work;
  only the page for adding the key is not opened for you.

## Does it work with Dolphin, VS Code, JetBrains IDEs, `rsync`, `scp`?

Yes, they all use OpenSSH's or Git's configuration. For Dolphin with libssh before 0.10.2 the doctor
offers the include with the full path.

## Does Keybund support FIDO2 / YubiKey keys (`ed25519-sk`)?

Existing `-sk` keys can be taken over like any key file (**Use an existing key**). Creating them is not
supported yet.

## Is there a Windows or macOS version?

macOS 11 or newer is supported. Windows is not supported yet.

## Which languages does the app speak?

English and German. It follows the system language (German for `de_*`, English otherwise); switch under
**Settings → Language**. Errors, doctor checks and connection tests follow. The command line is English.
A new language is one more `app/messages/<lang>.json`, see [Development](development.md#translations).

## How is Keybund licensed?

GPL-3.0. You may use it for anything, also commercially. A changed version you pass on must stay under
the GPL with its source code. A commercial license without these obligations is available via
[teufel-it.de](https://teufel-it.de).
