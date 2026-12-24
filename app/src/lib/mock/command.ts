import type { Profile } from "../bindings";
import { type Args, MockError, type MockState, msg } from "./state";

/** What a mocked Tauri command gets: the state it reads and changes, and its arguments. */
export interface Context {
  state: MockState;
  args: Args;
}

export type Commands = Record<string, (ctx: Context) => unknown>;

export const sleep = (ms: number) => new Promise((r) => setTimeout(r, ms));

/** `history::forget_changed_hosts`: an old result does not vouch for a new address. */
export function forgetChangedHosts(state: MockState, before: Profile, after: Profile) {
  for (const h of before.hosts) {
    const kept = after.hosts.some(
      (x) =>
        x.hostname === h.hostname &&
        x.alias === h.alias &&
        x.user === h.user &&
        x.port === h.port &&
        x.provider === h.provider,
    );
    if (!kept) state.lastTests.delete(`${after.id}/${h.alias ?? h.hostname}`);
  }
}

export function openUrl(state: MockState, url: string) {
  if (!url.startsWith("https://")) throw new MockError("not_https", msg("error_notHttps", { url }));
  if (state.openFails) throw new MockError("tool_missing", msg("error_toolMissing", { tool: "xdg-open" }));
  state.openedUrls.push(url);
  if (state.openTabs) window.open(url, "_blank", "noopener");
}
