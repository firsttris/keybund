import type { Check, HostEntry, ImportProposal, Plan, Provider } from "../bindings";
import { slugify } from "../utils";
import { lineDiff } from "./render";
import { host, type MockState, msg, profile, type SshBlock } from "./state";

// --- ~/.ssh/config import (mirrors crates/core/src/import.rs) ---------------

export function renderSshConfig(blocks: SshBlock[]): string {
  const body = blocks
    .map(
      (b) =>
        `${b.comment ? `# ${b.comment}\n` : ""}Host ${b.pattern}\n    HostName ${b.hostname}\n    User git\n    IdentityFile ${b.identity}\n    IdentitiesOnly yes\n`,
    )
    .join("\n");
  return `Include ~/.ssh/config.d/keybund.conf\n${body ? `\n${body}` : ""}`;
}

function coveringHosts(state: MockState, b: SshBlock): HostEntry[] {
  return state.profiles
    .filter((p) => !p.archived && p.key.path === b.identity)
    .flatMap((p) => p.hosts.filter((h) => h.alias === b.pattern || (!h.alias && h.hostname === b.pattern)));
}

export function covered(state: MockState, b: SshBlock): boolean {
  return coveringHosts(state, b).length > 0;
}

/** Covered and with nothing Keybund would lose: the cleanup takes it out (`import::migrated_blocks`). */
export function removable(state: MockState, b: SshBlock): boolean {
  return !b.other?.length && coveringHosts(state, b).some((h) => !b.proxyJump || h.proxy_jump);
}

export function detectProvider(hostname: string): Provider {
  if (hostname.includes("github")) return "github";
  if (hostname.includes("bitbucket")) return "bitbucket";
  if (hostname.includes("gitlab")) return "gitlab";
  return "generic";
}

export function proposals(state: MockState): ImportProposal[] {
  let defaultGiven = state.defaultProfile !== null;
  const taken = new Set(state.profiles.map((p) => p.id));
  return state.sshBlocks
    .filter((b) => !covered(state, b))
    .map((b) => {
      const file = b.identity
        .split("/")
        .pop()!
        .replace(/_(ed25519|rsa|ecdsa)$/, "");
      let id = file === "id" || file.startsWith("id_") ? slugify(b.pattern) : slugify(file);
      for (let n = 2; taken.has(id); n++) id = `${id.replace(/-\d+$/, "")}-${n}`;
      taken.add(id);
      const provider = detectProvider(b.hostname);
      const plainGit = b.pattern === b.hostname && provider !== "generic";
      const asDefault = plainGit && !defaultGiven;
      if (asDefault) defaultGiven = true;
      // A shared git host (github.com …) never gets a Host block of its own (mirrors import.rs shared_host).
      const shared =
        ["github.com", "gitlab.com", "bitbucket.org"].includes(b.hostname) ||
        state.profiles.some((p) => p.hosts.some((h) => h.hostname === b.hostname));
      const noAlias = asDefault || (plainGit && shared) || (b.pattern === b.hostname && provider === "generic");
      return {
        profile: profile({
          id,
          name: b.comment ?? b.pattern,
          key: { path: b.identity, comment: null },
          hosts: [host(b.hostname, provider, { alias: noAlias ? null : b.pattern, proxy_jump: b.proxyJump ?? null })],
        }),
        make_default: asDefault,
        blocks: [b.pattern],
        key_exists: state.keys.has(b.identity),
        notes: [
          ...(asDefault ? [msg("import_becomesDefault", { host: b.hostname })] : []),
          ...(b.other?.length ? [msg("import_keepsBlock", { host: b.pattern, options: b.other.join(", ") })] : []),
        ],
      };
    });
}

export function cleanupPlan(state: MockState): Plan {
  const remaining = state.sshBlocks.filter((b) => !removable(state, b));
  if (remaining.length === state.sshBlocks.length) return { changes: [] };
  const change = lineDiff("~/.ssh/config", renderSshConfig(state.sshBlocks), renderSshConfig(remaining));
  return { changes: [{ ...change, user_file: true }] };
}

export function sshConfigChecks(state: MockState): Check[] {
  const shared = state.profiles
    .filter((p) => !p.archived)
    .flatMap((p) => p.hosts.filter((h) => !h.alias).map((h) => h.hostname));
  return state.sshBlocks.flatMap((b): Check[] => {
    const mixes = shared.includes(b.pattern);
    const isCovered = removable(state, b);
    if (!mixes && !isCovered) return [];
    return [
      {
        id: `ssh-config-${b.pattern}`,
        status: "warn",
        title: isCovered
          ? mixes
            ? msg("doctor_sshConfig_old", { host: b.pattern })
            : msg("doctor_sshConfig_duplicate", { host: b.pattern })
          : msg("doctor_sshConfig_global", { host: b.pattern }),
        detail: isCovered
          ? mixes
            ? msg("doctor_sshConfig_old_detail", { key: b.identity })
            : msg("doctor_sshConfig_duplicate_detail")
          : msg("doctor_sshConfig_global_detail", { key: b.identity }),
        fix: isCovered ? { type: "cleanup_ssh_config" } : null,
      },
    ];
  });
}
