import type { NewProject, Profile } from "../bindings";
import { sshPatterns } from "./render";
import { MockError, type MockState, msg } from "./state";

// --- paths and validation (mirror crates/core/src/store.rs) -----------------

/** The home of the seeded user (key comments say tristan@zentrale). */
export const HOME = "/home/tristan";

/** `Env::expand`: `~` and `~/…` become absolute. */
export function expand(path: string): string {
  if (path === "~") return HOME;
  return path.startsWith("~/") ? `${HOME}/${path.slice(2)}` : path;
}

/** `Env::contract`: the home prefix becomes `~` again. */
export function contract(path: string): string {
  if (path === HOME) return "~";
  return path.startsWith(`${HOME}/`) ? `~/${path.slice(HOME.length + 1)}` : path;
}

/** `store::lexical`: `.` and `..` resolved without the file system, `//` collapsed. */
export function lexical(path: string): string {
  const absolute = path.startsWith("/");
  const out: string[] = [];
  for (const part of path.split("/")) {
    if (part === "" || part === ".") continue;
    if (part === "..") {
      if (out.length > 0 && out[out.length - 1] !== "..") out.pop();
      else if (!absolute) out.push("..");
      continue;
    }
    out.push(part);
  }
  return `${absolute ? "/" : ""}${out.join("/")}` || (absolute ? "/" : ".");
}

/**
 * `store::normalize_folder`: expanded, lexically cleaned, written with `~`
 * and a trailing `/` (without it gitdir: would not match subfolders). The
 * real one also resolves symlinks of the existing part.
 */
export function normalizeFolder(f: string): string {
  const t = f.trim();
  const s = contract(lexical(expand(t)));
  return s.endsWith("/") ? s : `${s}/`;
}

/** `store::normalize_dir`: a settings folder, absolute or below `~`, without a trailing `/`. */
export function normalizeDir(input: string): string {
  const t = input.trim();
  if (!(t.startsWith("/") || t === "~" || t.startsWith("~/"))) {
    throw new MockError("invalid_path", msg("error_invalidPath", { path: t }));
  }
  const s = contract(expand(t));
  return s.length > 1 ? s.replace(/\/+$/, "") : s;
}

/** `store::is_valid_id`: a–z, 0–9, - and _, at most 64 characters. */
export function isValidId(id: string): boolean {
  return id.length > 0 && id.length <= 64 && /^[a-z0-9_-]+$/.test(id);
}

/** `char::is_control`: C0 and C1 control characters (and DEL). */
const hasControl = (v: string) =>
  [...v].some((c) => c.charCodeAt(0) < 0x20 || (c.charCodeAt(0) >= 0x7f && c.charCodeAt(0) < 0xa0));
const invalidValue = (field: string, value: string) =>
  new MockError("invalid_value", msg("error_invalidValue", { value, field: msg(`field_${field}`) }));

/** `store::check_values`: what ends up verbatim in ssh and git configs. */
function checkValues(p: Profile) {
  const printable = (field: string, value: string) => {
    if (hasControl(value)) throw invalidValue(field, value);
  };
  // A token for `Host` / `HostName` / `User`: no spaces, wildcards, quotes or leading '-'.
  const token = (field: string, value: string) => {
    if (value === "" || value.startsWith("-") || hasControl(value) || /[\s*?!,"'#%[\]]/.test(value)) {
      throw invalidValue(field, value);
    }
  };
  printable("name", p.name);
  printable("key", p.key.path);
  // ssh expands % and ${…} in IdentityFile, a quote would end the quoted path, a backslash is swallowed.
  if (/["%\\]/.test(p.key.path) || p.key.path.includes("${")) throw invalidValue("key", p.key.path);
  // ssh resolves a relative IdentityFile against the directory it runs in.
  if (p.key.path && !(p.key.path.startsWith("/") || p.key.path.startsWith("~/")))
    throw new MockError("invalid_path", msg("error_invalidPath", { path: p.key.path }));
  if (p.git) {
    printable("gitName", p.git.name);
    printable("gitEmail", p.git.email);
    // The e-mail is the principal in allowed_signers, a pattern line of its own.
    if (p.git.sign && p.git.email.trim() && /[\s,*?!]/.test(p.git.email)) throw invalidValue("gitEmail", p.git.email);
  }
  for (const f of p.folders) {
    printable("folder", f);
    // gitdir: patterns are globs; git compares the real path, so `..` would never match.
    const dotted = f.split("/").some((c) => c === "." || c === "..");
    if (/["*?[\\]/.test(f) || !(f.startsWith("/") || f.startsWith("~/")) || dotted) {
      throw new MockError("invalid_path", msg("error_invalidPath", { path: f }));
    }
  }
  const seen = new Set<string>();
  for (const h of p.hosts) {
    token("hostname", h.hostname);
    if (h.alias != null) token("alias", h.alias);
    if (h.user != null) token("user", h.user);
    if (h.proxy_jump != null && !h.proxy_jump.split(",").every((hop) => /^(?!-)[a-zA-Z0-9._@:[\]/-]+$/.test(hop)))
      throw invalidValue("proxyJump", h.proxy_jump);
    // Port 0 is no port: ssh would silently use 22.
    if (h.port === 0) throw invalidValue("port", "0");
    // The same account or server twice in one key: two identical blocks, two identical rows.
    const same = `${h.hostname.toLowerCase()}\u0000${h.alias?.toLowerCase() ?? ""}`;
    if (seen.has(same)) throw new MockError("duplicate_host", msg("error_duplicateHost", { hostname: h.hostname }));
    seen.add(same);
  }
}

/** `store::validate` (+ `validate_in`), in the same order. */
export function validate(profiles: Profile[], defaultProfile: string | null = null) {
  const ids = new Set<string>();
  const aliases = new Set<string>();
  for (const p of profiles) {
    if (!isValidId(p.id)) throw new MockError("invalid_id", msg("error_invalidId", { id: p.id }));
    if (ids.has(p.id)) throw new MockError("duplicate_id", msg("error_duplicateId", { id: p.id }));
    ids.add(p.id);
    if (!p.name.trim()) throw new MockError("missing_name", msg("error_missingName", { id: p.id }));
    checkValues(p);
    if (p.git?.sign && !p.git.email.trim())
      throw new MockError("sign_without_email", msg("error_signWithoutEmail", { id: p.id }));
    if (p.archived) continue;
    for (const h of p.hosts) {
      for (const pattern of sshPatterns(h)) {
        // ssh matches Host patterns case-sensitively, but two keys for `NAS` and `nas` would only confuse.
        if (aliases.has(pattern.toLowerCase()))
          throw new MockError("duplicate_alias", msg("error_duplicateAlias", { host: pattern }));
        aliases.add(pattern.toLowerCase());
      }
    }
  }
  if (defaultProfile !== null && !profiles.some((p) => p.id === defaultProfile && !p.archived))
    throw new MockError("default_profile_missing", msg("error_defaultProfileMissing", { id: defaultProfile }));
  // Folders must not be nested, compared as real paths: includeIf would apply both.
  const slashed = (f: string) => (f.endsWith("/") ? f : `${f}/`);
  const folders = profiles.filter((p) => !p.archived).flatMap((p) => p.folders);
  for (let i = 0; i < folders.length; i++)
    for (let j = i + 1; j < folders.length; j++) {
      const [a, b] = [slashed(expand(folders[i])), slashed(expand(folders[j]))];
      if (a.startsWith(b) || b.startsWith(a))
        throw new MockError("nested_folders", msg("error_nestedFolders", { a: folders[i], b: folders[j] }));
    }
}

/**
 * Like `api::normalized`: trimmed values, empty optionals dropped, folders
 * normalized. Host names are stored in lower case so `ssh nas` and
 * `ssh NAS.local` agree.
 */
export function normalized(profile: Profile): Profile {
  const p = structuredClone(profile);
  p.id = p.id.trim();
  p.name = p.name.trim();
  p.folders = p.folders.filter((f) => f.trim()).map(normalizeFolder);
  for (const h of p.hosts) {
    h.hostname = h.hostname.trim().toLowerCase();
    h.alias = h.alias?.trim().toLowerCase() || null;
    h.proxy_jump = h.proxy_jump?.replace(/\s+/g, "") || null;
    h.user = h.user?.trim() || null;
  }
  return p;
}

/** `api::with_new_profile`: the profiles and the default key as the new project would leave them. */
export function withNewProject(state: MockState, project: NewProject): { profiles: Profile[]; def: string | null } {
  if (state.profiles.some((p) => p.id === project.profile.id))
    throw new MockError("duplicate_id", msg("error_duplicateId", { id: project.profile.id }));
  const p = normalized(project.profile);
  if (project.key.type === "existing") p.key = { path: contract(expand(project.key.path)), comment: null };
  const profiles = [...state.profiles, p];
  // Only on request: a standard key replaces ssh's own key choice for every repo outside the git folders.
  const def = project.make_default ? p.id : state.defaultProfile;
  validate(profiles, def);
  return { profiles, def };
}
