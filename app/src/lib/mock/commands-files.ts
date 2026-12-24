import type {
  ApplyReport,
  FileChange,
  Fix,
  ImportDone,
  ImportProposal,
  Paths,
  Plan,
  TransferItem,
  UninstallOptions,
  UninstallPreview,
} from "../bindings";
import { type Commands, type Context, sleep } from "./command";
import { doctorReport } from "./doctor";
import { applyConfigs, lineDiff, markApplied, planFor } from "./render";
import { cleanupPlan, proposals, removable, renderSshConfig } from "./ssh-config";
import { MockError, msg } from "./state";
import { readExport, transferImport, transferState } from "./transfer";
import { normalizeFolder, validate } from "./validate";

function uninstall({ state, args }: Context, cmd: "uninstall_preview" | "uninstall_apply") {
  const opts = args.opts as UninstallOptions;
  const files: FileChange[] = [];
  if (state.installed) {
    files.push({
      ...lineDiff(
        "~/.ssh/config",
        renderSshConfig(state.sshBlocks),
        renderSshConfig(state.sshBlocks).replace("Include ~/.ssh/config.d/keybund.conf\n\n", ""),
      ),
      user_file: true,
    });
    for (const [path, content] of state.applied) files.push(lineDiff(path, content, undefined));
  }
  if (opts.purge) files.push(lineDiff("~/.config/keybund/profiles.toml", "default_profile = …\n", undefined));
  const plan: Plan = { changes: files };
  if (cmd === "uninstall_preview") return { plan, backups_available: true } satisfies UninstallPreview;
  if (JSON.stringify(plan.changes.map((c) => c.diff)) !== JSON.stringify(args.expectedDiffs))
    throw new MockError("stale_plan", msg("error_stalePlan", { path: plan.changes[0]?.path ?? "" }));
  state.installed = false;
  state.applied = new Map();
  if (opts.purge) {
    state.profiles = [];
    state.defaultProfile = null;
  }
  const report: ApplyReport = {
    written: ["~/.ssh/config"],
    deleted: files.slice(1).map((f) => f.path),
    backups: [],
  };
  return report;
}

export const filesCommands: Commands = {
  plan_changes: ({ state }) => {
    return planFor(state);
  },
  apply_changes: ({ state, args }) => {
    const plan = planFor(state);
    const expected = args.expectedDiffs as string[];
    if (JSON.stringify(plan.changes.map((c) => c.diff)) !== JSON.stringify(expected))
      throw new MockError("stale_plan", msg("error_stalePlan", { path: plan.changes[0]?.path ?? "" }));
    applyConfigs(state);
    const report: ApplyReport = {
      written: plan.changes.filter((c) => c.kind !== "delete").map((c) => c.path),
      deleted: plan.changes.filter((c) => c.kind === "delete").map((c) => c.path),
      backups: [],
    };
    return report;
  },
  run_doctor: ({ state }) => {
    return doctorReport(state);
  },
  fix_doctor: ({ state, args }) => {
    const fix = args.fix as Fix;
    if (fix.type === "move_ssh_include") state.doctorIncludeOnTop = true;
    if (fix.type === "apply") markApplied(state);
    if (fix.type === "absolute_ssh_include") state.settings = { ...state.settings, absolute_ssh_include: true };
    if (fix.type === "cleanup_ssh_config") state.sshBlocks = state.sshBlocks.filter((b) => !removable(state, b));
    return doctorReport(state);
  },
  paths: ({ state }) => {
    const result: Paths = {
      profiles_file: "~/.config/keybund/profiles.toml",
      ssh_config: "~/.ssh/config",
      ssh_keybund_conf: "~/.ssh/config.d/keybund.conf",
      gitconfig: "~/.gitconfig",
      index_gitconfig: "~/.config/keybund/git/index.gitconfig",
      platform: state.platform,
    };
    return result;
  },
  import_proposals: ({ state }) => {
    return proposals(state);
  },
  import_skipped: ({ state }) => {
    return structuredClone(state.skippedBlocks);
  },
  import_profiles: ({ state, args }) => {
    const chosen = args.chosen as ImportProposal[];
    const added = chosen.map((c) => ({
      ...structuredClone(c.profile),
      folders: c.profile.folders.map(normalizeFolder),
    }));
    const profiles = [...state.profiles, ...added];
    const def = chosen.find((c) => c.make_default);
    validate(profiles, def ? def.profile.id : state.defaultProfile);
    state.profiles = profiles;
    if (def) state.defaultProfile = def.profile.id;
    applyConfigs(state);
    const done: ImportDone = {
      ids: added.map((p) => p.id),
      report: { written: [...state.applied.keys()], deleted: [], backups: [] },
    };
    if (args.removeOld && cleanupPlan(state).changes.length) {
      state.sshBlocks = state.sshBlocks.filter((b) => !removable(state, b));
      done.report.written.push("~/.ssh/config");
      done.report.backups.push("~/.ssh/config.keybund-backup");
    }
    return done;
  },
  export_settings: ({ state, args }) => {
    state.exports.set(
      String(args.path),
      structuredClone({
        profiles: state.profiles.map((p) => ({ ...p, next_key: null })),
        defaultProfile: state.defaultProfile,
        settings: state.settings,
      }),
    );
    return null;
  },
  transfer_preview: ({ state, args }) => {
    return readExport(state, String(args.path)).profiles.map(
      (p): TransferItem => ({
        profile: structuredClone(p),
        state: transferState(state, p),
        key_exists: state.keys.has(p.key.path),
      }),
    );
  },
  transfer_import: async ({ state, args }) => {
    await sleep(state.latency);
    return transferImport(state, readExport(state, String(args.path)), args.ids as string[]);
  },
  cleanup_preview: ({ state }) => {
    return cleanupPlan(state);
  },
  cleanup_apply: ({ state, args }) => {
    const plan = cleanupPlan(state);
    if (JSON.stringify(plan.changes.map((c) => c.diff)) !== JSON.stringify(args.expectedDiffs))
      throw new MockError("stale_plan", msg("error_stalePlan", { path: plan.changes[0]?.path ?? "" }));
    state.sshBlocks = state.sshBlocks.filter((b) => !removable(state, b));
    const report: ApplyReport = {
      written: ["~/.ssh/config"],
      deleted: [],
      backups: ["~/.ssh/config.keybund-backup"],
    };
    return report;
  },
  uninstall_preview: (ctx) => uninstall(ctx, "uninstall_preview"),
  uninstall_apply: (ctx) => uninstall(ctx, "uninstall_apply"),
};
