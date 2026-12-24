import type {
  ArchiveResult,
  CreatedProject,
  GeneratedFile,
  HostEntry,
  ImportCandidate,
  Msg,
  NewProject,
  Profile,
  ProfileDefaults,
  ProfilesView,
  Settings,
} from "../bindings";
import { slugify } from "../utils";
import {
  type Commands,
  type Context,
  followKey,
  forgetChangedHosts,
  openUrl,
  removeKeyUrls,
  sleep,
  usesKey,
} from "./command";
import { applyConfigs, includeIfBlocks, planFor, renderProfileGitconfig, sshHostBlocks } from "./render";
import { proposals } from "./ssh-config";
import { MockError, msg, profile } from "./state";
import { normalizeDir, normalized, normalizeFolder, validate, withNewProject } from "./validate";
import { find, keyInfo, nextProfile, view } from "./views";

async function addHost({ state, args }: Context, cmd: "preview_add_host" | "add_host") {
  if (cmd === "add_host") await sleep(state.latency);
  const p = find(state, String(args.id));
  const host = normalized({ ...profile({ id: p.id, name: p.name }), hosts: [args.host as HostEntry] }).hosts[0];
  const next = { ...structuredClone(p), hosts: [...p.hosts, host] };
  const profiles = state.profiles.map((x) => (x.id === p.id ? next : x));
  validate(profiles, state.defaultProfile);
  if (cmd === "preview_add_host") return planFor(state, profiles);
  state.profiles = profiles;
  applyConfigs(state);
  return view(state, next);
}

export const profilesCommands: Commands = {
  load_profiles: ({ state }) => {
    const result: ProfilesView = {
      default_profile: state.defaultProfile,
      profiles: state.profiles.map((p) => view(state, p)),
      pending_changes: planFor(state).changes.length,
      import_available: proposals(state).length,
      last_applied: state.lastApplied,
      global_identity: structuredClone(state.globalIdentity),
    };
    return result;
  },
  profile_defaults: ({ state, args }) => {
    const id = slugify(String(args.name ?? ""));
    const keyPath = `${state.settings.keys_dir}/${id}_ed25519`;
    const result: ProfileDefaults = {
      id,
      key_path: keyPath,
      folder: `${state.settings.projects_dir}/${id}/`,
      key_comment: `tristan@zentrale-${id}`,
      key_exists: state.keys.has(keyPath),
      id_taken: state.profiles.some((p) => p.id === id),
    };
    return result;
  },
  settings: ({ state }) => {
    return structuredClone(state.settings);
  },
  update_settings: ({ state, args }) => {
    const next = structuredClone(args.settings as Settings);
    next.projects_dir = normalizeDir(next.projects_dir);
    next.keys_dir = normalizeDir(next.keys_dir);
    state.settings = next;
    applyConfigs(state);
    return structuredClone(next);
  },
  check_update: ({ state }) => {
    if (!state.settings.check_updates) return null;
    state.updateChecks++;
    return state.newestVersion;
  },
  normalize_folder: ({ args }) => {
    return normalizeFolder(String(args.folder));
  },
  preview_new_project: ({ state, args }) => {
    const { profiles, def } = withNewProject(state, args.project as NewProject);
    return planFor(state, profiles, def);
  },
  create_project: async ({ state, args }) => {
    await sleep(state.latency);
    const project = args.project as NewProject;
    const { profiles, def } = withNewProject(state, project);
    const p = profiles[profiles.length - 1];
    if (project.key.type === "generate") {
      if (state.keys.has(p.key.path)) throw new MockError("key_exists", msg("error_keyExists", { path: p.key.path }));
      state.keys.set(p.key.path, {
        ageDays: 0,
        comment: project.key.comment,
        passphrase: project.key.passphrase ?? "",
      });
      p.key.comment = project.key.comment;
    } else if (!state.keys.has(p.key.path)) {
      throw new MockError("key_missing", msg("error_keyMissing", { path: p.key.path }));
    }
    state.profiles = profiles;
    state.defaultProfile = def;
    const plan = planFor(state);
    applyConfigs(state);
    const v = view(state, p);
    state.clipboard = v.key.public_key ?? null;
    let openError: Msg | null = null;
    if (args.openProviderPage && v.add_key_urls[0]) {
      try {
        openUrl(state, v.add_key_urls[0].url);
      } catch (e) {
        openError = (e as MockError).message;
      }
    }
    const created: CreatedProject = {
      profile: v,
      report: { written: plan.changes.map((c) => c.path), deleted: [], backups: [] },
      public_key: v.key.public_key ?? "",
      open_error: openError,
    };
    return created;
  },
  update_profile: async ({ state, args }) => {
    await sleep(state.latency);
    const next = normalized(args.profile as Profile);
    const profiles = state.profiles.map((p) => (p.id === next.id ? next : p));
    const before = find(state, next.id);
    validate(profiles, state.defaultProfile);
    state.profiles = profiles;
    forgetChangedHosts(state, before, next);
    applyConfigs(state);
    return view(state, next);
  },
  set_default_profile: ({ state, args }) => {
    const id = (args.id as string | null) ?? null;
    if (id && !state.profiles.some((p) => p.id === id && !p.archived))
      throw new MockError("default_profile_missing", msg("error_defaultProfileMissing", { id }));
    state.defaultProfile = id;
    applyConfigs(state);
    return null;
  },
  copy_public_key: ({ state, args }) => {
    const found = find(state, String(args.id));
    const { path } = (args.next ? nextProfile(found) : found).key;
    const key = keyInfo(state, path).public_key;
    if (!key) throw new MockError("key_missing", msg("error_keyMissing", { path }));
    state.clipboard = key;
    return key;
  },
  preview_add_host: (ctx) => addHost(ctx, "preview_add_host"),
  add_host: (ctx) => addHost(ctx, "add_host"),
  archive_profile: ({ state, args }) => {
    const p = find(state, String(args.id));
    if (p.archived) throw new MockError("archived", msg("error_archived", { id: p.id }));
    if (p.next_key) throw new MockError("rotation_running", msg("error_rotationRunning", { id: p.id }));
    const file = p.key.path.split("/").pop()!;
    const newPath = `~/.ssh/archive/${file}`;
    // Another active key entry uses the same file: it stays where it is.
    const shared = state.profiles.some((x) => x.id !== p.id && !x.archived && x.key.path === p.key.path);
    if (!shared && state.keys.has(newPath))
      throw new MockError("key_exists", msg("error_keyExists", { path: newPath }));
    if (!shared) {
      const key = state.keys.get(p.key.path);
      state.keys.delete(p.key.path);
      if (key) state.keys.set(newPath, key);
      followKey(state, p.key.path, newPath);
      p.key = { ...p.key, path: newPath };
    }
    p.archived = true;
    if (state.defaultProfile === p.id) state.defaultProfile = null;
    // `history::forget`: an archived key has no test to show.
    for (const k of [...state.lastTests.keys()]) {
      if (k === p.id || k.startsWith(`${p.id}/`)) state.lastTests.delete(k);
    }
    applyConfigs(state);
    const result: ArchiveResult = {
      key_path: p.key.path,
      remove_key_urls: removeKeyUrls(p),
    };
    return result;
  },
  restore_profile: ({ state, args }) => {
    const p = find(state, String(args.id));
    if (!p.archived) throw new MockError("not_archived", msg("error_notArchived", { id: p.id }));
    const key = state.keys.get(p.key.path);
    if (!key) throw new MockError("key_missing", msg("error_keyMissing", { path: p.key.path }));
    const inArchive = p.key.path.startsWith("~/.ssh/archive/");
    const path = inArchive ? `${state.settings.keys_dir}/${p.key.path.split("/").pop()}` : p.key.path;
    if (inArchive && state.keys.has(path)) throw new MockError("key_exists", msg("error_keyExists", { path }));
    const next = { ...structuredClone(p), archived: false, key: { ...p.key, path } };
    const profiles = state.profiles.map((x) => (x.id === p.id ? next : x));
    validate(profiles, state.defaultProfile);
    state.keys.delete(p.key.path);
    state.keys.set(path, key);
    state.profiles = profiles;
    followKey(state, p.key.path, path);
    applyConfigs(state);
    return path;
  },
  delete_profile: ({ state, args }) => {
    const p = find(state, String(args.id));
    if (!p.archived) throw new MockError("not_archived", msg("error_notArchived", { id: p.id }));
    state.profiles = state.profiles.filter((x) => x.id !== p.id);
    const shared = state.profiles.some((x) => x.key.path === p.key.path);
    if (p.key.path.startsWith("~/.ssh/archive/") && !shared) state.keys.delete(p.key.path);
    return null;
  },
  generated_config: ({ state, args }) => {
    const p = find(state, String(args.id));
    const files: GeneratedFile[] = [
      { path: `~/.config/keybund/git/${p.id}.gitconfig`, content: renderProfileGitconfig(p), excerpt: false },
    ];
    if (p.folders.length)
      files.push({ path: "~/.config/keybund/git/index.gitconfig", content: includeIfBlocks(p), excerpt: true });
    const ssh = sshHostBlocks(p, state.settings);
    if (ssh) files.push({ path: "~/.ssh/config.d/keybund.conf", content: ssh, excerpt: true });
    return files;
  },
  scan_keys: ({ state }) => {
    const result: ImportCandidate[] = [...state.keys.keys()]
      .filter((k) => !k.includes("/archive/"))
      .sort()
      .map((k) => ({ key: keyInfo(state, k), used_by: state.profiles.find((p) => usesKey(p, k))?.id ?? null }));
    return result;
  },
};
