import type {
  GlobalIdentity,
  HostEntry,
  LastTest,
  Msg,
  Platform,
  Profile,
  Provider,
  Settings,
  SkippedBlock,
} from "../bindings";
import { renderAll } from "./render";

export type Args = Record<string, unknown>;

/** A message as the Rust side sends it: a catalog key and its arguments. */
export function msg(key: string, args: Record<string, string | number | Msg> = {}): Msg {
  return {
    key,
    args: Object.fromEntries(Object.entries(args).map(([k, v]) => [k, typeof v === "number" ? String(v) : v])),
  };
}

export class MockError {
  constructor(
    public kind: string,
    public message: Msg,
  ) {}
}

export const ADD_KEY_URL: Record<Provider, ((host: string) => string) | null> = {
  github: (h) => `https://${h}/settings/ssh/new`,
  gitlab: (h) => `https://${h}/-/user_settings/ssh_keys`,
  bitbucket: () => "https://bitbucket.org/account/settings/ssh-keys/",
  generic: null,
};

export const PROVIDER_NAME: Record<Provider, string> = {
  github: "GitHub",
  gitlab: "GitLab",
  bitbucket: "Bitbucket",
  generic: "Server",
};

export function host(hostname: string, provider: Provider, extra: Partial<HostEntry> = {}): HostEntry {
  return { alias: null, hostname, user: null, port: null, proxy_jump: null, provider, ...extra };
}

export function profile(p: Partial<Profile> & Pick<Profile, "id" | "name">): Profile {
  return {
    color: null,
    key: { path: `~/.ssh/${p.id}_ed25519`, comment: null },
    git: null,
    folders: [],
    archived: false,
    next_key: null,
    hosts: [],
    ...p,
  };
}

/** Deterministic fake public key / fingerprint per key path. */
export function fakeKey(path: string): { blob: string; fingerprint: string } {
  let h = 2166136261;
  for (const c of path) h = Math.imul(h ^ c.charCodeAt(0), 16777619) >>> 0;
  const chars = "ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
  let s = "";
  for (let i = 0; i < 43; i++) {
    h = Math.imul(h ^ (h >>> 13), 1274126177) >>> 0;
    s += chars[h % 64];
  }
  return { blob: `AAAAC3NzaC1lZDI1NTE5AAAAI${s.slice(0, 43)}`, fingerprint: `SHA256:${s}` };
}

export interface MockState {
  defaultProfile: string | null;
  profiles: Profile[];
  /** Key paths that exist, with their age in days. */
  /** The newest release, as the tags on GitHub would say. */
  newestVersion: string | null;
  updateChecks: number;
  keys: Map<string, { ageDays: number; comment: string; passphrase?: string }>;
  /** Rendered file contents as last applied. */
  applied: Map<string, string>;
  lastTests: Map<string, LastTest>;
  doctorIncludeOnTop: boolean;
  openedUrls: string[];
  /** What `open_server` opened: `ssh nas`, `sftp://nas`. */
  openedServers: string[];
  /** Files written by `export_settings` or brought from another computer. */
  exports: Map<string, ExportFile>;
  /** What the user picks in the file dialog (`null`: cancelled). */
  dialogFile: string | null;
  /** Simulates a missing xdg-open. */
  openFails: boolean;
  /** Opens real browser tabs (browser preview); off in tests. */
  openTabs: boolean;
  clipboard: string | null;
  cloned: string[];
  /** Repositories whose `origin` goes over HTTPS: folder → URL (`remotes`). */
  httpsRepos: Map<string, string>;
  /** Artificial latency for slow commands (ms). */
  latency: number;
  /** Host blocks of the user's own ~/.ssh/config. */
  sshBlocks: SshBlock[];
  /** Sections of it the import cannot read (`import::skipped_blocks`). */
  skippedBlocks: SkippedBlock[];
  /** Profile whose connection test logs in with another key from ~/.ssh/config. */
  otherKeyFor: string | null;
  /** Keybund's include lines are in the user's files. */
  installed: boolean;
  /** `hostname:keypath` pairs installed on servers via install_key. */
  installedKeys: string[];
  /** Hostnames that time out. */
  unreachable: string[];
  /** `hostname:keypath` pairs the user pasted into git accounts (by hand). */
  accountKeys: string[];
  settings: Settings;
  /** Key paths loaded in ssh-agent (`null`: no agent). */
  agentKeys: string[] | null;
  /** When the configs were last written (ms). */
  lastApplied: number | null;
  /** `user.name` / `user.email` from ~/.gitconfig. */
  globalIdentity: GlobalIdentity;
  /** libssh version of an installed Dolphin (`null`: no Dolphin). */
  dolphinLibssh: string | null;
  /** The system the backend runs on (`Env::platform`). */
  platform: Platform;
  /** known_hosts names (`host` or `[host]:port`) whose key is stored. */
  knownHosts: string[];
  /** profiles.toml cannot be parsed: the detail of the `config_parse` error every load fails with. */
  configError: string | null;
  /** `host_key_check` fails with this error kind (`tool_missing`, `io`, …). */
  hostKeyError: string | null;
  /** Writing the configs fails with this detail: profiles.toml is saved, the configs are not. */
  applyError: string | null;
}

/** The content of an export file (`transfer::export`). */
export interface ExportFile {
  profiles: Profile[];
  defaultProfile: string | null;
  settings: Settings;
}

export interface SshBlock {
  pattern: string;
  hostname: string;
  identity: string;
  comment: string | null;
  /** Options Keybund does not carry over (`HostBlock::other`); such a block stays. */
  other?: string[];
  proxyJump?: string;
}

const EXPORT_FILE = "/home/tristan/keybund-export.toml";

/** From the laptop: Kunde B as here, Acme with another folder, a new server. */
function demoExport(profiles: Profile[]): ExportFile {
  const [acme, kundeB] = ["acme", "kunde-b"].map((id) => structuredClone(profiles.find((p) => p.id === id)!));
  return {
    profiles: [
      { ...acme, folders: ["~/work/acme/"] },
      kundeB,
      profile({
        id: "heimserver",
        name: "Heimserver",
        color: "cyan",
        hosts: [host("192.168.1.20", "generic", { alias: "nas", user: "admin" })],
      }),
    ],
    defaultProfile: null,
    settings: {
      projects_dir: "~/work",
      keys_dir: "~/.ssh",
      absolute_ssh_include: false,
      check_updates: false,
      known_hosts_per_profile: true,
    },
  };
}

export function seedState(): MockState {
  const profiles = [
    profile({
      id: "privat",
      name: "Privat",
      color: "emerald",
      key: { path: "~/.ssh/privat_ed25519", comment: "tristan@zentrale" },
      git: { name: "Tristan", email: "tristan@privat.de", sign: true },
      folders: ["~/dev/privat/"],
      hosts: [
        host("github.com", "github"),
        host("1.2.3.4", "generic", { alias: "meinserver", user: "tristan", port: 22 }),
      ],
    }),
    profile({
      id: "acme",
      name: "Acme",
      color: "blue",
      key: { path: "~/.ssh/acme_ed25519", comment: "tristan@zentrale-acme" },
      git: { name: "Tristan", email: "tristan@kunde.de", sign: false },
      folders: ["~/dev/acme/"],
      hosts: [host("gitlab.kunde.de", "gitlab")],
    }),
    profile({
      id: "kunde-b",
      name: "Kunde B",
      color: "violet",
      git: { name: "Tristan", email: "tristan@kunde-b.de", sign: false },
      folders: ["~/dev/kunde-b/"],
      hosts: [host("github.com", "github")],
    }),
    profile({
      id: "altprojekt",
      name: "Altprojekt",
      color: "amber",
      key: { path: "~/.ssh/archive/altprojekt_ed25519", comment: null },
      git: { name: "Tristan", email: "tristan@altprojekt.de", sign: false },
      folders: ["~/dev/altprojekt/"],
      archived: true,
      hosts: [host("github.com", "github")],
    }),
  ];
  const state: MockState = {
    defaultProfile: "privat",
    profiles,
    keys: new Map([
      ["~/.ssh/privat_ed25519", { ageDays: 420, comment: "tristan@zentrale" }],
      ["~/.ssh/acme_ed25519", { ageDays: 221, comment: "tristan@zentrale-acme" }],
      ["~/.ssh/kunde-b_ed25519", { ageDays: 35, comment: "tristan@zentrale-kunde-b" }],
      ["~/.ssh/archive/altprojekt_ed25519", { ageDays: 900, comment: "tristan@altprojekt" }],
      ["~/.ssh/id_ed25519", { ageDays: 1300, comment: "tristan@laptop" }],
      ["~/.ssh/nebenjob/id_ed25519", { ageDays: 500, comment: "tristan@nebenjob" }],
      ["~/.ssh/nordlicht-media_ed25519", { ageDays: 600, comment: "tristan@nordlicht-media" }],
    ]),
    applied: new Map(),
    lastTests: new Map([
      [
        "acme/gitlab.kunde.de",
        {
          host: "gitlab.kunde.de",
          success: true,
          account: "@tristan",
          message: msg("probe_connected", { account: "@tristan" }),
          at: Date.now() - 120_000,
        },
      ],
    ]),
    doctorIncludeOnTop: false,
    openedUrls: [],
    newestVersion: null,
    updateChecks: 0,
    openedServers: [],
    exports: new Map([[EXPORT_FILE, demoExport(profiles)]]),
    dialogFile: EXPORT_FILE,
    openFails: false,
    openTabs: false,
    clipboard: null,
    cloned: [],
    httpsRepos: new Map([["~/dev/acme/altes-repo", "https://gitlab.kunde.de/team/altes-repo.git"]]),
    latency: 300,
    sshBlocks: [
      {
        pattern: "nebenjob",
        hostname: "github.com",
        identity: "~/.ssh/nebenjob/id_ed25519",
        comment: "Nebenjob Account",
      },
      {
        pattern: "gitlab.nordlicht.de",
        hostname: "gitlab.nordlicht.de",
        identity: "~/.ssh/nordlicht-media_ed25519",
        comment: "Nordlicht-Media",
      },
    ],
    skippedBlocks: [],
    otherKeyFor: null,
    installed: true,
    installedKeys: [],
    accountKeys: [],
    knownHosts: ["1.2.3.4", "gitlab.kunde.de"],
    dolphinLibssh: null,
    platform: "linux",
    agentKeys: ["~/.ssh/privat_ed25519", "~/.ssh/acme_ed25519"],
    lastApplied: Date.now() - 3 * 3_600_000,
    globalIdentity: { name: "Tristan Teufel", email: "tristanteufel@example.org" },
    settings: {
      projects_dir: "~/dev",
      keys_dir: "~/.ssh",
      absolute_ssh_include: false,
      check_updates: false,
      known_hosts_per_profile: true,
    },
    unreachable: [],
    configError: null,
    hostKeyError: null,
    applyError: null,
  };
  state.applied = renderAll(state);
  return state;
}
