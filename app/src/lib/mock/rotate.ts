import type { ArchiveResult, KeyRef, Profile } from "../bindings";
import { type Commands, followKey, removeKeyUrls, usesKey } from "./command";
import { applyConfigs } from "./render";
import { MockError, type MockState, msg } from "./state";
import { find, nextProfile } from "./views";

function forget(state: MockState, id: string) {
  for (const k of [...state.lastTests.keys()]) if (k.startsWith(`${id}/`)) state.lastTests.delete(k);
}

function newKey(state: MockState, p: Profile): KeyRef {
  const dir = p.key.path.slice(0, p.key.path.lastIndexOf("/"));
  const base = `${p.id}-${new Date().toISOString().slice(0, 7)}`;
  const free = (name: string) => !state.keys.has(`${dir}/${name}`) && !state.keys.has(`~/.ssh/archive/${name}`);
  let name = `${base}_ed25519`;
  for (let n = 2; !free(name); n++) name = `${base}-${n}_ed25519`;
  return { path: `${dir}/${name}`, comment: state.keys.get(p.key.path)?.comment ?? p.key.comment ?? p.id };
}

export const rotateCommands: Commands = {
  change_passphrase: ({ state, args }) => {
    const { path } = find(state, String(args.id)).key;
    const key = state.keys.get(path);
    if (!key) throw new MockError("key_missing", msg("error_keyMissing", { path }));
    // ssh-keygen asks for the old passphrase only if there is one.
    if (key.passphrase && key.passphrase !== args.old)
      throw new MockError("wrong_passphrase", msg("error_wrongPassphrase", { path }));
    key.passphrase = String(args.new);
    return null;
  },
  rotate_start: ({ state, args }) => {
    const p = find(state, String(args.id));
    if (p.archived) throw new MockError("archived", msg("error_archived", { id: p.id }));
    if (p.next_key) throw new MockError("rotation_running", msg("error_rotationRunning", { id: p.id }));
    p.next_key = newKey(state, p);
    state.keys.set(p.next_key.path, {
      ageDays: 0,
      comment: p.next_key.comment ?? "",
      passphrase: String(args.passphrase ?? ""),
    });
    return null;
  },
  rotate_cancel: ({ state, args }) => {
    const p = find(state, String(args.id));
    const next = nextProfile(p);
    forget(state, next.id);
    p.next_key = null;
    if (!state.profiles.some((x) => usesKey(x, next.key.path))) state.keys.delete(next.key.path);
    return null;
  },
  rotate_finish: ({ state, args }) => {
    const p = find(state, String(args.id));
    const next = nextProfile(p);
    const old = p.key.path;
    const shared = state.profiles.some((x) => x.id !== p.id && !x.archived && x.key.path === old);
    const path = shared ? old : `~/.ssh/archive/${old.split("/").pop()}`;
    if (!shared) {
      if (state.keys.has(path)) throw new MockError("key_exists", msg("error_keyExists", { path }));
      const key = state.keys.get(old);
      state.keys.delete(old);
      if (key) state.keys.set(path, key);
      followKey(state, old, path);
    }
    forget(state, p.id);
    for (const [k, test] of [...state.lastTests])
      if (k.startsWith(`${next.id}/`)) state.lastTests.set(k.replace("+next/", "/"), test);
    forget(state, next.id);
    p.key = next.key;
    p.next_key = null;
    applyConfigs(state);
    return { key_path: path, remove_key_urls: removeKeyUrls(p) } satisfies ArchiveResult;
  },
};
