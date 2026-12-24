import type { ClonePreview, HostKeyCheck, InstallResult, ProbeResult } from "../bindings";
import { type Commands, openUrl, sleep } from "./command";
import { MockError, msg, PROVIDER_NAME } from "./state";
import {
  find,
  hostFingerprint,
  hostKeyFailure,
  hostKeyKnown,
  hostOf,
  knownName,
  nextProfile,
  PINNED_HOSTS,
  testSummary,
} from "./views";
import { which } from "./which";

export const connectionsCommands: Commands = {
  open_url: ({ state, args }) => {
    openUrl(state, String(args.url));
    return null;
  },
  open_server: ({ state, args }) => {
    const p = find(state, String(args.id));
    if (p.archived) throw new MockError("archived", msg("error_archived", { id: p.id }));
    const h = p.hosts.find((x) => x.alias === args.host || x.hostname === args.host);
    if (h?.provider !== "generic")
      throw new MockError("no_host", msg("error_noSuchHost", { id: p.id, host: String(args.host) }));
    const terminal = args.how === "terminal";
    if (state.openFails)
      throw new MockError(
        "tool_missing",
        msg("error_toolMissing", { tool: terminal ? "xdg-terminal-exec" : "xdg-open" }),
      );
    state.openedServers.push(`${terminal ? "ssh " : "sftp://"}${h.alias ?? h.hostname}`);
    return null;
  },
  test_connection: async ({ state, args }) => {
    await sleep(state.latency);
    const found = find(state, String(args.id));
    const p = args.next ? nextProfile(found) : found;
    // `history::record`: per host, every result; an old per-key entry gives way.
    const remember = (result: ProbeResult) => {
      state.lastTests.delete(p.id);
      state.lastTests.set(`${p.id}/${result.host}`, {
        host: result.host,
        success: result.success,
        account: result.account,
        message: result.message,
        at: Date.now(),
      });
      return result;
    };
    const wanted = args.host as string | null | undefined;
    const h = wanted ? p.hosts.find((x) => x.alias === wanted || x.hostname === wanted) : p.hosts[0];
    if (!h)
      throw new MockError(
        "no_host",
        wanted ? msg("error_noSuchHost", { id: p.id, host: wanted }) : msg("error_noHost", { id: p.id }),
      );
    // Like StrictHostKeyChecking=yes: no connection to an unconfirmed host.
    const pinned = PINNED_HOSTS.includes(h.hostname) && (!h.port || h.port === 22);
    const unconfirmed = !hostKeyKnown(state, h) && !pinned && !state.unreachable.includes(h.hostname);
    if (unconfirmed) {
      return remember({
        success: false,
        host: h.alias ?? h.hostname,
        account: null,
        message: msg("probe_hostKeyUnconfirmed", { host: h.hostname }),
        output: "Host key verification failed.",
        command: `ssh -T -o StrictHostKeyChecking=yes ${h.alias ?? h.hostname}`,
        used_key: null,
        other_key: false,
        key_rejected: false,
        steps: [
          { ok: null, text: msg("step_connecting", { host: h.hostname, port: h.port ?? 22 }) },
          { ok: false, text: msg("step_hostKeyFailed") },
        ],
        log: "Host key verification failed.",
      });
    }
    // A new key is nowhere yet, and Kunde B's key is not in its GitHub account until it is uploaded.
    const where = `${h.hostname}:${p.key.path}`;
    const known = !args.next && p.id !== "kunde-b";
    const registered = known || state.accountKeys.includes(where) || state.installedKeys.includes(where);
    const ok = registered && !state.unreachable.includes(h.hostname);
    const user = h.user ?? (h.provider === "generic" ? "tristan" : "git");
    const steps: ProbeResult["steps"] = state.unreachable.includes(h.hostname)
      ? [
          { ok: null, text: msg("step_connecting", { host: h.hostname, port: h.port ?? 22 }) },
          { ok: false, text: msg("step_noConnection", { reason: "Connection timed out" }) },
        ]
      : [
          ...(h.alias
            ? [{ ok: null, text: msg("step_config", { file: "~/.ssh/config.d/keybund.conf", host: h.alias }) }]
            : []),
          { ok: null, text: msg("step_connecting", { host: h.hostname, port: h.port ?? 22 }) },
          { ok: true, text: msg("step_connected") },
          { ok: null, text: msg("step_user", { user }) },
          { ok: true, text: msg("step_hostKeyOk") },
          { ok: null, text: msg("step_offer", { key: p.key.path }) },
          ok
            ? { ok: true, text: msg("step_accepted", { key: p.key.path }) }
            : { ok: false, text: msg("step_rejected") },
          ok
            ? { ok: true, text: msg("step_loggedIn") }
            : {
                ok: false,
                text: msg("step_server", { line: `${user}@${h.hostname}: Permission denied (publickey).` }),
              },
        ];
    const result: ProbeResult = {
      success: ok,
      host: h.alias ?? h.hostname,
      account: ok && h.provider !== "generic" ? "@tristan" : null,
      message: ok
        ? h.provider === "generic"
          ? msg("probe_loggedIn")
          : msg("probe_connected", { account: "@tristan" })
        : h.provider === "generic"
          ? msg("probe_keyUnknown_server")
          : msg("probe_keyUnknown", { provider: PROVIDER_NAME[h.provider] }),
      output: ok ? "Hi tristan! You've successfully authenticated." : "Permission denied (publickey).",
      command: `ssh -T -o PasswordAuthentication=no -o IdentitiesOnly=yes -o AddKeysToAgent=yes -i ${p.key.path} ${h.alias ?? h.hostname}`,
      used_key: ok ? p.key.path : null,
      other_key: false,
      key_rejected: !registered && !state.unreachable.includes(h.hostname),
      steps,
      log: [
        `OpenSSH_9.6p1`,
        `debug1: Connecting to ${h.hostname} port ${h.port ?? 22}.`,
        ...steps.map((s) => `debug1: ${s.text.key}`),
      ].join("\n"),
    };
    if (state.otherKeyFor === p.id) {
      Object.assign(result, {
        success: false,
        other_key: true,
        key_rejected: true,
        used_key: "~/.ssh/privat_ed25519",
        account: "@firsttris",
        message: msg("probe_otherKey_as", { account: "@firsttris", key: "~/.ssh/privat_ed25519" }),
      });
    }
    return remember(result);
  },
  install_key: async ({ state, args }) => {
    await sleep(state.latency);
    const found = find(state, String(args.id));
    const p = args.next ? nextProfile(found) : found;
    const name = String(args.host);
    const h = p.hosts.find((x) => x.alias === name || x.hostname === name);
    if (!h) throw new MockError("no_host", msg("error_noSuchHost", { id: p.id, host: name }));
    const key = `${h.hostname}:${p.key.path}`;
    if (!hostKeyKnown(state, h) && !state.unreachable.includes(h.hostname)) {
      return {
        success: false,
        already_present: false,
        message: msg("probe_hostKeyUnconfirmed", { host: h.hostname }),
        output: "Host key verification failed.",
      } satisfies InstallResult;
    }
    if (state.unreachable.includes(h.hostname)) {
      return {
        success: false,
        already_present: false,
        message: msg("probe_unreachable", { host: name }),
        output: "ssh: connect to host … Connection timed out",
      } satisfies InstallResult;
    }
    const already = state.installedKeys.includes(key);
    if (!already) state.installedKeys.push(key);
    return {
      success: true,
      already_present: already,
      message: already ? msg("install_present", { host: name }) : msg("install_added", { host: name }),
      output: "",
    } satisfies InstallResult;
  },
  host_key_check: async ({ state, args }) => {
    // ssh-keyscan takes a moment; meanwhile a second test may start.
    await sleep(state.latency);
    const { p, h } = hostOf(state, String(args.id), args.host as string | null);
    if (state.hostKeyError !== null) throw hostKeyFailure(state.hostKeyError, h);
    if (hostKeyKnown(state, h)) return { state: "known" } satisfies HostKeyCheck;
    if (PINNED_HOSTS.includes(h.hostname) && (!h.port || h.port === 22)) {
      state.knownHosts.push(knownName(h));
      return { state: "pinned" } satisfies HostKeyCheck;
    }
    if (state.unreachable.includes(h.hostname))
      return { state: "unreachable", host: h.hostname } satisfies HostKeyCheck;
    return {
      state: "unknown",
      host: knownName(h),
      file:
        h.provider === "generic" && state.settings.known_hosts_per_profile
          ? `~/.ssh/known_hosts.d/${p.id}`
          : "~/.ssh/known_hosts",
      keys: [{ key_type: "ssh-ed25519", fingerprint: hostFingerprint(h) }],
    } satisfies HostKeyCheck;
  },
  trust_host_key: ({ state, args }) => {
    const { h } = hostOf(state, String(args.id), args.host as string | null);
    if (!(args.fingerprints as string[]).includes(hostFingerprint(h))) {
      throw new MockError("host_key_changed", msg("error_hostKeyChanged", { host: h.hostname }));
    }
    state.knownHosts.push(knownName(h));
    return null;
  },
  last_test: ({ state, args }) => {
    return testSummary(state, find(state, String(args.id)));
  },
  clone_preview: ({ state, args }) => {
    const url = String(args.url).trim();
    const m = url.match(/^(?:[a-z+]+:\/\/)?(?:[^@/]+@)?([^:/]+)(?::\d+)?[:/](.+?)\/?$/);
    if (!m) throw new MockError("invalid_url", msg("error_invalidUrl", { url }));
    const [, hostname, path] = m;
    const name = path
      .split("/")
      .pop()!
      .replace(/\.git$/, "");
    const active = state.profiles.filter((p) => !p.archived);
    const matching = active.filter((p) => p.hosts.some((h) => h.hostname === hostname || h.alias === hostname));
    const list = matching.length ? matching : active;
    const result: ClonePreview = {
      repo: { host: hostname, path, name },
      matched: matching.length > 0,
      candidates: list.map((p) => ({
        profile_id: p.id,
        profile_name: p.name,
        target: p.folders[0] ? `${p.folders[0]}${name}` : null,
      })),
    };
    return result;
  },
  clone_repo: async ({ state, args }) => {
    await sleep(state.latency);
    const p = find(state, String(args.profileId));
    const name = String(args.url)
      .split(/[/:]/)
      .pop()!
      .replace(/\.git$/, "");
    const target = (args.target as string | null) || (p.folders[0] ? `${p.folders[0]}${name}` : null);
    if (!target) throw new MockError("no_folder", msg("error_noFolder", { id: p.id }));
    if (state.cloned.includes(target))
      throw new MockError("target_exists", msg("error_targetExists", { path: target }));
    state.cloned.push(target);
    return target;
  },
  which: async ({ state, args }) => {
    await sleep(state.latency / 3);
    return which(state, String(args.query));
  },
};
