import type { HttpsRepo, RepoRemote } from "../bindings";
import type { Commands } from "./command";
import type { MockState } from "./state";
import { find } from "./views";

/** `remotes::https_repos`: repositories in the key's folders that reach its accounts over HTTPS. */
function httpsRepos(state: MockState, id: string): HttpsRepo[] {
  const p = find(state, id);
  if (p.archived) return [];
  return [...state.httpsRepos].flatMap(([path, url]) => {
    const { hostname, pathname } = new URL(url);
    const host = p.hosts.find((h) => h.provider !== "generic" && h.hostname === hostname);
    if (!host || !p.folders.some((f) => path.startsWith(f))) return [];
    const repo = pathname.slice(1);
    const user = host.user ?? "git";
    const port = host.port && host.port !== 22 ? host.port : null;
    const ssh_url = port ? `ssh://${user}@${hostname}:${port}/${repo}` : `${user}@${hostname}:${repo}`;
    return [{ path, remote: "origin", url, ssh_url }];
  });
}

export const remotesCommands: Commands = {
  https_repos: ({ state, args }) => httpsRepos(state, String(args.id)),
  switch_to_ssh: ({ state, args }) => {
    const chosen = args.repos as RepoRemote[];
    const done = httpsRepos(state, String(args.id)).filter((r) => chosen.some((c) => c.path === r.path));
    for (const r of done) state.httpsRepos.delete(r.path);
    return done;
  },
};
