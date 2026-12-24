import type { HostEntry, KeyInfo, LastTest, Profile, ProfileView, Rotation } from "../bindings";
import { ADD_KEY_URL, fakeKey, MockError, type MockState, msg } from "./state";

// --- views -----------------------------------------------------------------

export function keyInfo(state: MockState, path: string): KeyInfo {
  const key = state.keys.get(path);
  const fake = fakeKey(path);
  const created = key ? new Date(Date.now() - key.ageDays * 86_400_000).toISOString().slice(0, 10) : null;
  return {
    path,
    pub_path: `${path}.pub`,
    private_exists: !!key,
    public_exists: !!key,
    key_type: key ? "ssh-ed25519" : null,
    fingerprint: key ? fake.fingerprint : null,
    comment: key?.comment ?? null,
    public_key: key ? `ssh-ed25519 ${fake.blob} ${key.comment}` : null,
    created,
    age_days: key?.ageDays ?? null,
  };
}

export const PINNED_HOSTS = ["github.com", "gitlab.com", "bitbucket.org"];

export function knownName(h: HostEntry): string {
  return h.port && h.port !== 22 ? `[${h.hostname}]:${h.port}` : h.hostname;
}

/** A stable fake fingerprint per host. */
export function hostFingerprint(h: HostEntry): string {
  return `SHA256:${fakeKey(`hostkey-${knownName(h)}`).fingerprint.slice(7)}`;
}

export function hostOf(state: MockState, id: string, host: string | null | undefined): { p: Profile; h: HostEntry } {
  const p = find(state, id);
  const h = host ? p.hosts.find((x) => x.alias === host || x.hostname === host) : p.hosts[0];
  if (!h)
    throw new MockError(
      "no_host",
      host ? msg("error_noSuchHost", { id: p.id, host }) : msg("error_noHost", { id: p.id }),
    );
  return { p, h };
}

export function hostKeyKnown(state: MockState, h: HostEntry): boolean {
  return state.knownHosts.includes(knownName(h));
}

/** The error `host_key_check` fails with when a test asks for one (`state.hostKeyError`). */
export function hostKeyFailure(kind: string, h: HostEntry): MockError {
  switch (kind) {
    case "tool_missing":
      return new MockError(kind, msg("error_toolMissing", { tool: "ssh-keyscan" }));
    case "io":
      return new MockError(kind, msg("error_io", { path: "~/.ssh/known_hosts", detail: "Permission denied" }));
    case "network":
      return new MockError(kind, msg("error_network", { host: h.hostname, detail: "Connection timed out" }));
    default:
      return new MockError(kind, msg("error_other", { detail: kind }));
  }
}

/** `history::host_tests`: the last test of each current host, in host order. */
export function hostTests(state: MockState, p: Profile): LastTest[] {
  return p.hosts.flatMap((h) => {
    const t = state.lastTests.get(`${p.id}/${h.alias ?? h.hostname}`);
    return t ? [t] : [];
  });
}

/** `history::summary`: the latest failing host, else the latest test, else an old per-key entry. */
export function testSummary(state: MockState, p: Profile): LastTest | null {
  const tests = hostTests(state, p);
  const latest = (list: LastTest[]) =>
    list.reduce<LastTest | null>((a, b) => (!a || (b.at ?? 0) > (a.at ?? 0) ? b : a), null);
  return latest(tests.filter((t) => !t.success)) ?? latest(tests) ?? state.lastTests.get(p.id) ?? null;
}

/** `rotate::next_profile`: the same uses with the new key, results kept apart. */
export function nextProfile(p: Profile): Profile {
  if (!p.next_key) throw new MockError("no_rotation", msg("error_noRotation", { id: p.id }));
  return { ...p, id: `${p.id}+next`, key: p.next_key, next_key: null };
}

function rotation(state: MockState, p: Profile): Rotation | null {
  if (!p.next_key) return null;
  return { key: keyInfo(state, p.next_key.path), host_tests: hostTests(state, nextProfile(p)) };
}

export function view(state: MockState, p: Profile): ProfileView {
  return {
    profile: structuredClone(p),
    key: keyInfo(state, p.key.path),
    is_default: state.defaultProfile === p.id,
    add_key_urls: p.hosts.flatMap((h) => {
      const url = ADD_KEY_URL[h.provider]?.(h.hostname);
      return url ? [{ host: h.hostname, provider: h.provider, url }] : [];
    }),
    last_test: testSummary(state, p),
    host_tests: hostTests(state, p),
    rotation: rotation(state, p),
    in_agent: state.agentKeys ? state.agentKeys.includes(p.key.path) : null,
  };
}

export function find(state: MockState, id: string): Profile {
  const p = state.profiles.find((x) => x.id === id);
  if (!p) throw new MockError("profile_not_found", msg("error_profileNotFound", { id }));
  return p;
}
