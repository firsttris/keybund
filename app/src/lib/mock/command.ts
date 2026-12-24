import type { Profile } from "../bindings";
import { ADD_KEY_URL, type Args, MockError, type MockState, msg } from "./state";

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
        x.proxy_jump === h.proxy_jump &&
        x.provider === h.provider,
    );
    if (kept) continue;
    for (const id of [after.id, `${after.id}+next`]) state.lastTests.delete(`${id}/${h.alias ?? h.hostname}`);
  }
}

/** `archive::is_used` for one entry: also the new key of a running replacement. */
export const usesKey = (p: Profile, path: string) => p.key.path === path || p.next_key?.path === path;

/** `archive::follow_key`: archived entries find a key file they share where it moved to. */
export function followKey(state: MockState, from: string, to: string) {
  for (const p of state.profiles) if (p.archived && p.key.path === from) p.key = { ...p.key, path: to };
}

/** `provider::keys_url`: where the provider lists the keys of an account. */
export function removeKeyUrls(p: Profile): string[] {
  return p.hosts.flatMap((h) =>
    h.provider === "github"
      ? [`https://${h.hostname}/settings/keys`]
      : ADD_KEY_URL[h.provider]
        ? [ADD_KEY_URL[h.provider]!(h.hostname)]
        : [],
  );
}

export function openUrl(state: MockState, url: string) {
  if (!url.startsWith("https://")) throw new MockError("not_https", msg("error_notHttps", { url }));
  if (state.openFails) throw new MockError("tool_missing", msg("error_toolMissing", { tool: "xdg-open" }));
  state.openedUrls.push(url);
  if (state.openTabs) window.open(url, "_blank", "noopener");
}
