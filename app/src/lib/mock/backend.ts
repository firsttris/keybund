/**
 * In-memory implementation of every Tauri command, used when the frontend
 * runs in a plain browser (`bun run dev:mock`), in unit tests and in the
 * Playwright E2E tests. It mirrors the Rust behavior closely enough to
 * exercise all screens, but writes nothing to disk.
 */

import type { Commands } from "./command";
import { connectionsCommands } from "./commands-connections";
import { filesCommands } from "./commands-files";
import { profilesCommands } from "./commands-profiles";
import { remotesCommands } from "./remotes";
import { rotateCommands } from "./rotate";
import { type Args, MockError, type MockState, msg, seedState } from "./state";

export { renderProfileGitconfig, sshPatterns } from "./render";
export type { ExportFile, MockState, SshBlock } from "./state";
export { msg, seedState } from "./state";
export { HOME, isValidId, normalizeFolder } from "./validate";
export { hostTests, testSummary } from "./views";

const pluginCommands: Commands = {
  "plugin:app|version": () => {
    return "0.1.0";
  },
  "plugin:dialog|open": ({ state, args }) => {
    return (args.options as { directory?: boolean }).directory ? "~/dev/neues-projekt" : state.dialogFile;
  },
  "plugin:dialog|save": ({ state }) => {
    return state.dialogFile;
  },
};

const commands: Commands = {
  ...profilesCommands,
  ...connectionsCommands,
  ...filesCommands,
  ...remotesCommands,
  ...rotateCommands,
  ...pluginCommands,
};

export function createMockBackend(state: MockState = seedState()) {
  async function handle(cmd: string, args: Args): Promise<unknown> {
    // Every command starts with `store::load`: a broken profiles.toml fails all of them.
    if (state.configError !== null && !cmd.startsWith("plugin:")) {
      throw new MockError("config_parse", msg("error_configParse", { detail: state.configError }));
    }
    const run = commands[cmd];
    if (!run) throw new MockError("other", msg("error_other", { detail: `unknown command: ${cmd}` }));
    return run({ state, args });
  }

  /** Same contract as Tauri: rejects with the serialized error. */
  async function invoke(cmd: string, args: Args = {}): Promise<unknown> {
    try {
      return await handle(cmd, args);
    } catch (e) {
      if (e instanceof MockError) throw { kind: e.kind, message: e.message };
      throw e;
    }
  }

  return { state, invoke };
}

export type MockBackend = ReturnType<typeof createMockBackend>;
