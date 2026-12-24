import type { Profile, Transferred, TransferState } from "../bindings";
import { forgetChangedHosts } from "./command";
import { applyConfigs } from "./render";
import { type ExportFile, MockError, type MockState, msg } from "./state";
import { validate } from "./validate";

// --- another computer (mirrors crates/core/src/transfer.rs) -----------------

export function readExport(state: MockState, path: string): ExportFile {
  const file = state.exports.get(path);
  if (!file) throw new MockError("not_an_export", msg("error_notAnExport", { detail: "[[profile]]" }));
  return file;
}

export function transferState(state: MockState, p: Profile): TransferState {
  const here = state.profiles.find((x) => x.id === p.id);
  if (!here) return "new";
  return JSON.stringify({ ...here, next_key: null }) === JSON.stringify(p) ? "same" : "different";
}

export function transferImport(state: MockState, file: ExportFile, ids: string[]): Transferred {
  const chosen = ids.map((id) => {
    const p = file.profiles.find((x) => x.id === id);
    if (!p) throw new MockError("profile_not_found", msg("error_profileNotFound", { id }));
    return structuredClone(p);
  });
  const profiles = [
    // A key replacement in progress is this computer's business.
    ...state.profiles.map((p) => {
      const c = chosen.find((x) => x.id === p.id);
      return c ? { ...c, next_key: p.next_key } : p;
    }),
    ...chosen.filter((c) => !state.profiles.some((p) => p.id === c.id)),
  ];
  const fromFile = file.defaultProfile && ids.includes(file.defaultProfile) ? file.defaultProfile : null;
  const def = state.defaultProfile ?? fromFile;
  validate(profiles, def);
  // The preferences count only on a computer without keys in Keybund.
  if (state.profiles.length === 0) state.settings = structuredClone(file.settings);
  for (const c of chosen) {
    const before = state.profiles.find((p) => p.id === c.id);
    if (before) forgetChangedHosts(state, before, c);
  }
  state.profiles = profiles;
  state.defaultProfile = def;
  applyConfigs(state);
  const missing = chosen.map((c) => c.key.path).filter((k) => !state.keys.has(k));
  return { ids, missing_keys: [...new Set(missing)] };
}
