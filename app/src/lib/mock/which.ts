import type { WhichResult } from "../bindings";
import { type MockState, msg } from "./state";
import { keyInfo } from "./views";

export function which(state: MockState, query: string): WhichResult {
  const q = query.trim();
  const base: WhichResult = {
    query: q,
    mode: "folder",
    key_path: null,
    fingerprint: null,
    profile_id: null,
    source: null,
    via: null,
    identities_only: null,
    git_name: null,
    git_email: null,
    hostname: null,
    user: null,
    port: null,
    agent_loaded: null,
    notes: [],
  };
  const active = state.profiles.filter((p) => !p.archived);
  const isPath = /^[~/.]/.test(q) || q.includes("/");
  if (isPath) {
    const dir = q.endsWith("/") ? q : `${q}/`;
    const match = active
      .flatMap((p) => p.folders.map((f) => ({ p, f })))
      .filter(({ f }) => dir.startsWith(f))
      .sort((a, b) => b.f.length - a.f.length)[0];
    const p = match?.p ?? active.find((x) => x.id === state.defaultProfile);
    if (!p) return { ...base, notes: [msg("which_noKey")] };
    return {
      ...base,
      key_path: p.key.path,
      fingerprint: keyInfo(state, p.key.path).fingerprint,
      profile_id: p.id,
      source: match ? `~/.config/keybund/git/${p.id}.gitconfig` : "~/.config/keybund/git/index.gitconfig",
      via: match ? msg("common_text", { text: `includeIf "gitdir:${match.f}"` }) : msg("which_viaDefault"),
      identities_only: true,
      git_name: p.git?.name ?? null,
      git_email: p.git?.email ?? null,
      agent_loaded: true,
      notes: [
        ...(match ? [] : [msg("which_defaultApplies")]),
        ...[...state.httpsRepos]
          .filter(([repo]) => dir.startsWith(`${repo}/`))
          .map(([, url]) => msg("which_httpsRemote", { remote: "origin", url })),
      ],
    };
  }
  const aliased = active.find((p) => p.hosts.some((h) => h.alias === q));
  if (aliased) {
    const h = aliased.hosts.find((x) => x.alias === q)!;
    return {
      ...base,
      mode: "host",
      key_path: aliased.key.path,
      fingerprint: keyInfo(state, aliased.key.path).fingerprint,
      profile_id: aliased.id,
      source: "~/.ssh/config.d/keybund.conf",
      via: msg("common_text", { text: `Host ${q}` }),
      identities_only: true,
      hostname: h.hostname,
      user: h.user,
      port: h.port ?? 22,
      agent_loaded: true,
    };
  }
  const users = active.filter((p) => p.hosts.some((h) => !h.alias && h.hostname === q));
  return {
    ...base,
    mode: "host",
    source: "ssh -G",
    hostname: q,
    port: 22,
    identities_only: false,
    notes: users.length
      ? [msg("which_folderDecides", { host: q, names: users.map((p) => p.name).join(", ") })]
      : [msg("which_unknownHost")],
  };
}
