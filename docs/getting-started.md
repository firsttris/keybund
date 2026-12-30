---
description: "The first ten minutes with Keybund: create a key, add it to GitHub, give it a Git folder or a server, test it and take over your SSH config."
---

# First steps

In ten minutes you set up a key for your client work on GitHub and one for a server. The labels are
those of the English interface; with a German system the app is in German (change it under
**Settings → Language**).

> [!TIP]
> Already have keys and a `~/.ssh/config`? Start with
> [Taking over an existing setup](#taking-over-an-existing-setup): your `Host` blocks become keys in
> one click, and the key files stay where they are.

## 1. Create a key

Click **New key**, give it a name you recognise – “Client C”, “Private”, “NAS” – and click
**Create key**.

![The “new key” form: a name, generate or take an existing key, an optional passphrase](screenshot-new-key.png)

- **Generate a new key** runs `ssh-keygen -t ed25519` and stores it as `~/.ssh/<name>_ed25519`
  (change the folder in the settings). GitHub, GitLab, Bitbucket and every current OpenSSH server
  accept Ed25519.
- **Use an existing key** picks a key from `~/.ssh`. Nothing is moved or copied.
- A **passphrase** is optional but recommended: it protects the key if someone gets your files.
  You type it once per session, then `ssh-agent` keeps the key unlocked (Keybund writes
  `AddKeysToAgent yes` everywhere).
- **More options** changes the comment at the end of the public key, by which you recognise it on
  GitHub or a server.

On the command line:

```sh
keybund new --name "Client C"         # asks the remaining questions in the terminal
```

## 2. Say where the key is used

A new key is not used anywhere yet. On its page, under **Where is this key used?**, add what it is for:

![A key page: default for Git, a Git folder, a GitHub account and a server, each with “add key” and “test”](screenshot-key.png)

### A Git folder

**Add: Git folder**, e.g. `~/dev/client-c/`:

- Every repository in it and below uses this key for `git push`, `pull` and `fetch`, whatever the
  remote URL.
- With the first folder you can set the **name and e-mail for commits**. Leave them empty to keep the
  identity from `~/.gitconfig`.
- **Where is the code?** (GitHub, GitLab, Bitbucket, or later) adds the matching Git account.

### A Git account

A **Git account** (GitHub, GitLab – also self-hosted, e.g. `gitlab.company.com` – or Bitbucket) means
the public key has to be in that account:

1. Click **Add key**. Keybund copies the public key and opens the page to paste it
   (e.g. `https://github.com/settings/ssh/new`).
2. Paste, save, click **Done – test now**.

> [!NOTE]
> Is the browser logged into the right account? The test shows the account GitHub or GitLab logged
> you in as (“Connected as @client-c-dev”).

### A server

**Server**: hostname or IP, an optional alias (`nas`), user and port. Then `ssh nas`,
`ssh 192.168.1.20`, `scp`, `sftp`, `rsync` and Dolphin's `sftp://nas` use this key.

- **Add key** works like `ssh-copy-id`: Keybund logs in the way that already works (another key, or
  the server's password, asked once) and appends the public key to `~/.ssh/authorized_keys` there.
- Before the first connection Keybund shows the server's **host key fingerprint**. Compare it with
  what the admin or console shows (`ssh-keygen -lf /etc/ssh/ssh_host_ed25519_key.pub` on the server),
  then click **Fingerprint matches**. GitHub, GitLab.com and Bitbucket keys are built in and need no
  confirmation. See [Security and host keys](security.md).

### The default key (optional)

**Default for Git** makes Git use this key in every repository **outside** your Git folders, e.g. a
quick clone in `~/Downloads`. Without one, ssh tries your keys as before. Set it on the key page or
under **Settings**.

## 3. Test

Every Git account and server has **Test**. It runs `ssh -T` with only this key
(`IdentitiesOnly=yes`) and explains each step: connection, host key, offered key, accepted key.

![A successful connection test with the step-by-step explanation and the ssh command to try it yourself](screenshot-test.png)

If the server does not know the key yet, the fixing button is next to it
(**Copy public key & open GitHub page**, **Add key on nas**). The last result is kept and shown on
the overview.

On the command line: `keybund test client-c` (exit code 0 on success).

## 4. Work as usual

Close Keybund. In `~/dev/client-c/` every `git push` uses the Client C key and commits carry its
e-mail; `ssh nas` uses the NAS key. To check what applies where, type a folder or host into the
sidebar search, or run `keybund which` in a repository:

```text
$ cd ~/dev/client-c/app && keybund which
~/dev/client-c/app
  Key            ~/.ssh/client-c_ed25519
  Fingerprint    SHA256:2LX3eQAAjZ38jLPbuDwcWxLYGoRXCyA4EahseK644Yf
  Name           Client C
  Source         ~/.config/keybund/git/client-c.gitconfig · via includeIf "gitdir:~/dev/client-c/"
  Git identity   Tristan <tristan@client-c.com>
  IdentitiesOnly yes, only this key is offered
  Agent          loaded
```

To clone a new repository into the right folder with the right key, use **Clone repository** or
`keybund clone git@github.com:client-c/app.git`.

## Taking over an existing setup

If your `~/.ssh/config` has blocks like

```sshconfig
# Side job
Host github-sidejob
    HostName github.com
    User git
    IdentityFile ~/.ssh/sidejob_ed25519
```

the overview offers **Take over** (e.g. **Take over 2 keys**):

1. Every `Host` block with its own `IdentityFile` becomes a key; the key files stay where they are.
   Aliases stay aliases; a plain `Host github.com` becomes the default key for github.com (if there is
   none yet).
2. Keybund writes its configuration.
3. The taken-over blocks are removed from `~/.ssh/config`, after a backup to
   `~/.ssh/config.keybund-backup`. You can untick this, but keep it ticked: a leftover
   `IdentityFile` for github.com makes ssh offer that key *in addition*, and a login can succeed with
   the wrong one.

Not taken over, or kept:

- Blocks with more than Keybund handles (`LocalForward`, `ProxyCommand`, several `IdentityFile`
  lines …) stay in `~/.ssh/config`; the card says which options those are.
- `Host` lines with several names or wildcards (`Host web1 web2`, `Host *.lan`) and `Match` blocks
  cannot become a key. Those with an `IdentityFile` are listed below the cards and stay as they are.

![Taking over an existing ~/.ssh/config: one card per key with name and optional Git folder](screenshot-import.png)

On the command line: `keybund import` (asks for each block) or `keybund import --all --yes`.

Then give the imported keys a Git folder where it makes sense, so commits there get the right identity.
