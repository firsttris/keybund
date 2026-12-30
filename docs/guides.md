---
description: "Step by step: two GitHub accounts on one computer, a Git e-mail per client, servers and NAS, signed commits and cloning with the right key."
---

# Common setups

What to click or type for the situations Keybund was built for, and what it writes.

## Two GitHub accounts on one computer

GitHub identifies you by the SSH key alone, and `ssh` offers the first key that GitHub accepts. So
`git push` fails with `ERROR: Permission to org/repo.git denied to private-user`, or uses the wrong
account. Fix: one key per account, each with its own Git folder.

1. **New key** “Private” → **Git folder** `~/dev/private/` → **GitHub** → **Add key**, paste it
   into your private account.
2. **New key** “Work” → **Git folder** `~/dev/work/` → **GitHub** → **Add key**, paste it into
   the work account.
3. Clone work repositories into `~/dev/work/`, private ones into `~/dev/private/`, with the normal
   `git@github.com:org/repo.git`.

### What Keybund writes

```ini title="~/.config/keybund/git/index.gitconfig"
[includeIf "gitdir:~/dev/private/"]
	path = ~/.config/keybund/git/private.gitconfig

[includeIf "gitdir:~/dev/work/"]
	path = ~/.config/keybund/git/work.gitconfig
```

```ini title="~/.config/keybund/git/work.gitconfig"
[user]
	email = you@company.com
[core]
	sshCommand = ssh -i ~/.ssh/work_ed25519 -o IdentitiesOnly=yes -o AddKeysToAgent=yes
```

`IdentitiesOnly=yes` stops ssh from trying other keys in `~/dev/work/`.

<details>
<summary>And without folders? The alias way</summary>

If repositories of both accounts must live side by side, give the Git account an **alias**
(**Git account** → alias `github-work`). Keybund writes

```sshconfig
Host github-work
    HostName github.com
    User git
    IdentityFile ~/.ssh/work_ed25519
    IdentitiesOnly yes
    AddKeysToAgent yes
```

Use `git@github-work:org/repo.git` as the remote URL
(`git remote set-url origin git@github-work:org/repo.git`). Keybund never writes a block for plain
`Host github.com`: it would push one key into every GitHub connection, including those of your other
keys.

</details>

## A different Git e-mail per client

The key's first Git folder asks for **Name in commits** and **E-mail in commits**; change them later
under **Git identity**. Empty fields mean “as in `~/.gitconfig`”, so you can set only the e-mail.

Keybund never touches your global identity in `~/.gitconfig`; it only reads it to prefill the form and
show what applies where. Check with `git config user.email` inside a repository, or type the folder
into the sidebar search.

## A server, a NAS or a Raspberry Pi

1. **New key** “NAS” (or your existing `id_ed25519`).
2. **Server**: hostname or IP `192.168.1.20`, alias `nas`, user `admin`, port if not 22.
3. **Add key**: asks the NAS's password once and puts the key into `~/.ssh/authorized_keys` there.
4. **Test**.

```sshconfig title="~/.ssh/config.d/keybund.conf"
# Key: NAS
Host nas 192.168.1.20
    HostName 192.168.1.20
    User admin
    IdentityFile ~/.ssh/nas_ed25519
    IdentitiesOnly yes
    AddKeysToAgent yes
    UserKnownHostsFile ~/.ssh/known_hosts.d/nas ~/.ssh/known_hosts
    UpdateHostKeys yes
```

The block matches alias **and** IP, so `ssh nas`, `ssh 192.168.1.20`, `scp file nas:`,
`rsync -a dir/ nas:backup/` and `sftp://nas` in Dolphin use the NAS key. The NAS's host key has its own
file, `~/.ssh/known_hosts.d/nas`, which is archived with the key.

> [!TIP]
> Dolphin does not find `sftp://nas`? It reads the ssh configuration through libssh, and versions
> before 0.10.2 (e.g. Ubuntu 22.04) do not understand `~` in `Include`. The doctor detects this and
> offers **Include with the full path**.

### Behind a jump host

For a server reachable only through another one, enter it under **Through another server** (or
`--proxy-jump bastion`): the alias of a server in Keybund, or `user@host:port`.

- Keybund writes `ProxyJump` into the `Host` block; `ssh`, `scp`, `git` and the connection test take
  that way, and each server gets its own key.
- Test the jump host first: its host key must be confirmed before anything goes through it.

## A self-hosted GitLab (or Gitea, Forgejo)

- **GitLab:** **Git account** → provider GitLab, hostname `gitlab.company.com` (port if not 22). With
  a Git folder it works like GitHub above. **Add key** opens
  `https://gitlab.company.com/-/user_settings/ssh_keys`.
- **Gitea, Forgejo, other Git servers:** add it as a **Server** (SSH user usually `git`). Keybund writes
  a `Host` block; you add the public key in the web interface yourself (**Copy public key**).

## Signing commits with your SSH key

GitHub and GitLab show a commit as **Verified** when its key is registered as a *signing key*.

1. On the key page, switch on **Sign commits** (needs an e-mail in the key's Git identity).
2. In GitHub, add the same public key a second time as **Signing Key** (authentication and signing keys
   are listed separately).

Keybund adds to the key's gitconfig:

```ini
[user]
	signingkey = ~/.ssh/work_ed25519.pub
[gpg]
	format = ssh
[commit]
	gpgsign = true
[gpg "ssh"]
	allowedSignersFile = ~/.config/keybund/allowed_signers
```

It keeps `~/.config/keybund/allowed_signers` current, so `git log --show-signature` verifies your own
commits locally. Tags are signed on request (`git tag -s`), not automatically.

## Cloning into the right folder with the right key

`cd ~/dev/client-c && git clone git@github.com:client-c/app.git` already works: Git reads the folder
rule of the new repository before it connects.

Cloned anywhere else (say `~/Downloads`), it takes the default key and GitHub answers “Repository not
found”. If you are not sure which folder it belongs to, use **Clone repository** or

```sh
keybund clone git@github.com:client-c/app.git
```

It picks the key for the host (or asks if several fit), proposes `~/dev/client-c/app` as target and runs
`git -c core.sshCommand="ssh -i … -o IdentitiesOnly=yes" clone -- <url> <target>`. The key applies to
this one command; then the folder rule takes over.

![Clone helper: the repository URL, the keys that fit and the target folder](screenshot-clone.png)

## Replacing an old or leaked key

> [!WARNING]
> If the key leaked, remove it at the provider first. On a server, delete its line in
> `~/.ssh/authorized_keys` only once the new key is there (or you have another way in): rotating logs
> in with the old key.

1. On the key's page choose **Replace key …** (or `keybund rotate client-a`). Keybund creates a new key
   and shows where it goes: it adds it to your servers with one click, and copies it and opens the
   page for GitHub, GitLab and Bitbucket. The old key stays in use meanwhile.
2. Once the tests are green, **Switch over** rewrites the configuration and archives the old key.
3. Remove the old key at the provider and from `~/.ssh/authorized_keys`, if not done already.

If you sign commits, add the new key as a signing key too. `git log --show-signature` checks against the
current key, so commits signed with the old one show as signed by an unknown key.

## When a client project ends

On the key's page, **Archive** moves the key pair to `~/.ssh/archive/`, removes its Git folders and
`Host` blocks and moves its known_hosts file along. The app (or `keybund archive client-c`) lists the
pages where you should delete the key at GitHub, GitLab or Bitbucket.

Archived keys stay under **Archive** in the sidebar: **Reactivate** restores everything, **Delete for
good** removes the key.

## Moving to another computer

1. Old computer: **Settings → Move to another computer → Export …**, or
   `keybund export keybund-export.toml`.
2. Copy that file and your keys from `~/.ssh` (each with its `.pub`) to the new computer. Keybund never
   reads private keys, so they are not in the file.
3. New computer: **Import …** at the same place, or `keybund import keybund-export.toml`.

Order does not matter: an entry whose key file is missing is imported as is, and Keybund says where the
file belongs. If ssh complains about *unprotected private key* permissions, the doctor fixes them.

| | |
|---|---|
| In the file | keys with name, colour and path, Git folders, Git identity and signing, accounts, servers, archived keys, the default key, folders for new keys and repositories |
| Not in the file | SSH keys, `~/.gitconfig`, confirmed host keys (Keybund asks once per server), language and appearance |

The file's settings and default key apply only where the new computer has none; keys already there stay.

## Using the CLI in scripts or dotfiles

Everything in the app is also a command. Commands that write show what they will change and ask first,
or take `--yes`; without a terminal they refuse instead of asking.

```sh
keybund new --name "Client C" --provider github --folder ~/dev/client-c \
  --git-email tristan@client-c.com --yes
keybund test client-c && echo "GitHub knows the key"
keybund doctor || echo "something needs attention"
```

`profiles.toml` is plain TOML, so it can live in your dotfiles; after copying it to a new machine,
`keybund apply` writes all configuration.

## Letting an AI agent use Keybund

An agent such as Claude Code would edit `~/.ssh/config` by hand unless it knows about `keybund`. Install
the instructions once per computer:

```sh
keybund skill install
```

New sessions then use Keybund for requests like “set up ssh for my new server”. For another skills
folder add `--dir <folder>`; `keybund skill` prints the text.

The instructions tell the agent to leave private keys alone, to show you a new server's fingerprint
instead of confirming it, and to ask before archiving or replacing anything.

> [!IMPORTANT]
> These are instructions, not a barrier: what an agent may run is decided by the permissions you give it.

Run the command again after an update. To remove it, delete `~/.claude/skills/keybund/`;
`keybund uninstall` leaves it in place.
