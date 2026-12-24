import { FolderOpen } from "lucide-react";
import { useState } from "react";
import { Button } from "@/components/ui/button";
import { Input } from "@/components/ui/input";
import { ErrorSlot, FieldError, FieldHint, Label } from "@/components/ui/label";
import { Select } from "@/components/ui/select";
import { api, errorMessage } from "@/lib/api";
import type { HostEntry, Profile, Provider } from "@/lib/bindings";
import { gitAccounts } from "@/lib/categories";
import { useProfiles, useSettings, useUpdateProfile } from "@/lib/queries";
import { pickFolder } from "@/lib/tauri";
import { defaultHostname, GIT_PROVIDERS, isValidEmail, providerLabel } from "@/lib/utils";
import { m } from "@/paraglide/messages";

const mono = "font-mono text-[13px]";

/**
 * Adds a git folder; asks for the git identity and the hoster if missing.
 * With `initial` it changes that folder and asks for nothing else.
 */
export function FolderForm({ profile, initial, onDone }: { profile: Profile; initial?: string; onDone: () => void }) {
  const update = useUpdateProfile(profile.id);
  const settings = useSettings();
  const all = useProfiles();
  // Asked with the first folder only; later folders share the key's identity (card below).
  const needsIdentity = !profile.git && profile.folders.length === 0;
  const global = all.data?.global_identity;
  // Usually the same person: the name from ~/.gitconfig or another key.
  const knownName = global?.name ?? all.data?.profiles.find((p) => p.profile.git?.name)?.profile.git?.name ?? "";
  const needsAccount = !initial && gitAccounts(profile).length === 0;
  const [folder, setFolder] = useState(initial ?? "");
  const [name, setName] = useState<string | null>(null);
  const [email, setEmail] = useState<string | null>(null);
  const [provider, setProvider] = useState<Provider | "">("github");
  const suggestion = `${settings.data?.projects_dir ?? "~/dev"}/${profile.id}/`;
  const gitName = name ?? knownName;
  const gitEmail = email ?? global?.email ?? "";
  const identityOk = !needsIdentity || (!!gitName.trim() && isValidEmail(gitEmail));
  const error = !folder.trim() || identityOk ? null : m.folder_errorIdentity();
  // Empty means the suggestion for a new folder only, never for a changed one.
  const canSave = identityOk && (!initial || !!folder.trim());
  const save = () => {
    const value = folder.trim() || suggestion;
    // The same as ~/.gitconfig: nothing of its own, the key follows the global identity.
    const sameAsGlobal = gitName.trim() === (global?.name ?? "") && gitEmail.trim() === (global?.email ?? "");
    const identity =
      needsIdentity && !sameAsGlobal ? { name: gitName.trim(), email: gitEmail.trim(), sign: false } : null;
    const account: HostEntry | null =
      needsAccount && provider
        ? { provider, hostname: defaultHostname(provider), alias: null, user: null, port: null, proxy_jump: null }
        : null;
    update.mutate(
      (p) => ({
        ...p,
        folders: initial ? p.folders.map((f) => (f === initial ? value : f)) : [...p.folders, value],
        git: identity ?? p.git,
        hosts: account && gitAccounts(p).length === 0 ? [...p.hosts, account] : p.hosts,
      }),
      { onSuccess: onDone },
    );
  };
  const browse = async () => {
    const picked = await pickFolder();
    if (picked) setFolder(await api.normalizeFolder(picked));
  };
  return (
    <form
      aria-label={initial ? m.usage_editFolder({ folder: initial }) : m.folder_formLabel()}
      className="flex flex-col gap-3 rounded-lg border border-border p-3"
      onSubmit={(e) => {
        e.preventDefault();
        if (canSave) save();
      }}
    >
      <div className="flex flex-col gap-1.5">
        <Label htmlFor="new-folder">{m.folder_label()}</Label>
        <div className="flex flex-wrap gap-2">
          <Input
            id="new-folder"
            className={`${mono} min-w-[220px] flex-1`}
            placeholder={suggestion}
            value={folder}
            onChange={(e) => setFolder(e.target.value)}
            autoFocus
          />
          <Button type="button" variant="outline" onClick={browse}>
            <FolderOpen aria-hidden />
            {m.folder_browse()}
          </Button>
        </div>
        <FieldHint>{initial ? m.folder_editHint() : m.folder_hint({ folder: suggestion })}</FieldHint>
      </div>
      {needsIdentity && (
        <div className="grid grid-cols-[repeat(auto-fit,minmax(200px,1fr))] gap-3">
          <div className="flex flex-col gap-1.5">
            <Label htmlFor="folder-git-name">{m.folder_gitName()}</Label>
            <Input id="folder-git-name" value={gitName} onChange={(e) => setName(e.target.value)} />
          </div>
          <div className="flex flex-col gap-1.5">
            <Label htmlFor="folder-git-mail">{m.folder_gitEmail()}</Label>
            <Input id="folder-git-mail" type="email" value={gitEmail} onChange={(e) => setEmail(e.target.value)} />
          </div>
          {global?.email && <FieldHint className="col-span-full">{m.folder_identityHint()}</FieldHint>}
        </div>
      )}
      {needsAccount && (
        <div className="flex flex-col gap-1.5">
          <Label htmlFor="folder-provider">{m.folder_provider()}</Label>
          <Select id="folder-provider" value={provider} onChange={(e) => setProvider(e.target.value as Provider | "")}>
            {GIT_PROVIDERS.map((p) => (
              <option key={p} value={p}>
                {providerLabel(p)}
              </option>
            ))}
            <option value="">{m.folder_providerLater()}</option>
          </Select>
          <FieldHint>{m.folder_providerHint()}</FieldHint>
        </div>
      )}
      <ErrorSlot message={error} />
      <div className="flex justify-end gap-2">
        <Button type="button" variant="ghost" size="sm" onClick={onDone}>
          {m.common_cancel()}
        </Button>
        <Button size="sm" type="submit" disabled={update.isPending || !canSave}>
          {m.folder_save()}
        </Button>
      </div>
      {update.isError && <FieldError>{errorMessage(update.error)}</FieldError>}
    </form>
  );
}
