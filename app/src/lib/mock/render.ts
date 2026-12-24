import type { FileChange, HostEntry, Plan, Profile, Settings } from "../bindings";
import { MockError, type MockState, msg } from "./state";

// --- rendering (mirrors crates/core/src/render.rs) -------------------------

const MANAGED = "# Managed by Keybund – manual changes will be overwritten.";

function sshCommand(path: string) {
  return `ssh -i ${path} -o IdentitiesOnly=yes -o AddKeysToAgent=yes`;
}

export function renderProfileGitconfig(p: Profile): string {
  let out = `${MANAGED}\n# Key: ${p.name}\n`;
  // Empty name or e-mail: git keeps the one from ~/.gitconfig.
  if (p.git && (p.git.name.trim() || p.git.email.trim() || p.git.sign)) {
    out += "[user]\n";
    if (p.git.name.trim()) out += `\tname = ${p.git.name}\n`;
    if (p.git.email.trim()) out += `\temail = ${p.git.email}\n`;
    if (p.git.sign) out += `\tsigningkey = ${p.key.path}.pub\n`;
  }
  out += `[core]\n\tsshCommand = ${sshCommand(p.key.path)}\n`;
  if (p.git?.sign)
    out +=
      '[gpg]\n\tformat = ssh\n[commit]\n\tgpgsign = true\n[gpg "ssh"]\n\tallowedSignersFile = ~/.config/keybund/allowed_signers\n';
  return out;
}

export function includeIfBlocks(p: Profile): string {
  return p.folders
    .map((f) => `[includeIf "gitdir:${f}"]\n\tpath = ~/.config/keybund/git/${p.id}.gitconfig\n`)
    .join("\n");
}

/** Mirrors HostEntry::ssh_patterns: servers by alias and hostname, git hosts only by alias. */
export function sshPatterns(h: HostEntry): string[] {
  const patterns = h.alias ? [h.alias] : [];
  if (h.provider === "generic" && !patterns.includes(h.hostname)) patterns.push(h.hostname);
  return patterns;
}

export function sshHostBlocks(p: Profile, settings?: Settings): string {
  return p.hosts
    .filter((h) => sshPatterns(h).length > 0 || h.proxy_jump)
    .map((h) => {
      // Without alias: only the way there, the key comes from the folder.
      if (!sshPatterns(h).length) return `# Key: ${p.name}\nHost ${h.hostname}\n    ProxyJump ${h.proxy_jump}\n`;
      let block = `# Key: ${p.name}\nHost ${sshPatterns(h).join(" ")}\n    HostName ${h.hostname}\n`;
      const user = h.user ?? (h.provider === "generic" ? null : "git");
      if (user) block += `    User ${user}\n`;
      if (h.port != null) block += `    Port ${h.port}\n`;
      if (h.proxy_jump) block += `    ProxyJump ${h.proxy_jump}\n`;
      block += `    IdentityFile ${p.key.path}\n    IdentitiesOnly yes\n    AddKeysToAgent yes\n`;
      if (settings?.known_hosts_per_profile && h.provider === "generic") {
        block += `    UserKnownHostsFile ~/.ssh/known_hosts.d/${p.id} ~/.ssh/known_hosts\n    UpdateHostKeys yes\n`;
      }
      return block;
    })
    .join("\n");
}

export function markApplied(state: MockState) {
  state.applied = renderAll(state);
  state.lastApplied = Date.now();
}

/** Like `save_and_apply`: profiles.toml is already saved when writing the configs fails. */
export function applyConfigs(state: MockState) {
  if (state.applyError !== null) {
    throw new MockError("io", msg("error_io", { path: "~/.ssh/config.d/keybund.conf", detail: state.applyError }));
  }
  markApplied(state);
}

export function renderAll(
  state: MockState,
  profiles = state.profiles,
  def = state.defaultProfile,
): Map<string, string> {
  const active = profiles.filter((p) => !p.archived);
  const files = new Map<string, string>();
  const ssh = active.map((p) => sshHostBlocks(p, state.settings)).filter(Boolean);
  files.set("~/.ssh/config.d/keybund.conf", `${MANAGED}\n${ssh.map((b) => `\n${b}`).join("")}\nHost *\n`);
  let index = `${MANAGED}\n# Included from ~/.gitconfig.\n`;
  const defProfile = active.find((p) => p.id === def);
  if (defProfile)
    index += `\n# Default key: ${defProfile.name}\n[core]\n\tsshCommand = ${sshCommand(defProfile.key.path)}\n`;
  for (const p of active) if (p.folders.length) index += `\n${includeIfBlocks(p)}`;
  files.set("~/.config/keybund/git/index.gitconfig", index);
  for (const p of active) files.set(`~/.config/keybund/git/${p.id}.gitconfig`, renderProfileGitconfig(p));
  return files;
}

export function lineDiff(path: string, oldText: string | undefined, newText: string | undefined): FileChange {
  const a = oldText ? oldText.split("\n").filter((l, i, arr) => i < arr.length - 1 || l) : [];
  const b = newText ? newText.split("\n").filter((l, i, arr) => i < arr.length - 1 || l) : [];
  const removed = a.filter((l) => !b.includes(l));
  const added = b.filter((l) => !a.includes(l));
  const body = [...a.map((l) => (b.includes(l) ? ` ${l}` : `-${l}`)), ...added.map((l) => `+${l}`)];
  return {
    path,
    kind: oldText === undefined ? "create" : newText === undefined ? "delete" : "modify",
    diff: `--- ${path}\n+++ ${path}\n@@ -1,${a.length} +1,${b.length} @@\n${body.join("\n")}\n`,
    added: added.length,
    removed: removed.length,
    user_file: false,
  };
}

export function planFor(state: MockState, profiles = state.profiles, def = state.defaultProfile): Plan {
  const next = renderAll(state, profiles, def);
  const paths = new Set([...state.applied.keys(), ...next.keys()]);
  const changes: FileChange[] = [];
  for (const path of paths) {
    const before = state.applied.get(path);
    const after = next.get(path);
    if (before !== after) changes.push(lineDiff(path, before, after));
  }
  return { changes };
}
