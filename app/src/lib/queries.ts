import { useMutation, useQuery, useQueryClient } from "@tanstack/react-query";
import { toast } from "sonner";
import { m } from "@/paraglide/messages";
import { ApiError, api, errorMessage } from "./api";
import type { Fix, ImportProposal, NewProject, OpenServer, Profile, RepoRemote, Settings } from "./bindings";
import { ensureHostKey } from "./host-keys";
import { t } from "./i18n";

export const keys = {
  profiles: ["profiles"] as const,
  plan: ["plan"] as const,
  doctor: ["doctor"] as const,
  generated: (id: string) => ["generated", id] as const,
  httpsRepos: (id: string) => ["https-repos", id] as const,
  which: (q: string) => ["which", q] as const,
  keys: ["keys"] as const,
  paths: ["paths"] as const,
  importProposals: ["import-proposals"] as const,
  importSkipped: ["import-skipped"] as const,
  cleanup: ["cleanup"] as const,
  settings: ["settings"] as const,
  update: ["update"] as const,
  transfer: (file: string) => ["transfer", file] as const,
};

export function useProfiles() {
  return useQuery({ queryKey: keys.profiles, queryFn: () => api.loadProfiles() });
}

export function useProfile(id: string) {
  const query = useProfiles();
  return { ...query, data: query.data?.profiles.find((p) => p.profile.id === id) };
}

/** The names ssh knows servers by (alias or address), of all active keys. */
export function useServerNames(): string[] {
  const active = useProfiles().data?.profiles.filter((v) => !v.profile.archived) ?? [];
  return active.flatMap((v) =>
    v.profile.hosts.filter((h) => h.provider === "generic").map((h) => h.alias ?? h.hostname),
  );
}

export function usePlan() {
  return useQuery({ queryKey: keys.plan, queryFn: () => api.planChanges() });
}

export function useDoctor() {
  return useQuery({ queryKey: keys.doctor, queryFn: () => api.runDoctor() });
}

export function useGeneratedConfig(id: string) {
  return useQuery({ queryKey: keys.generated(id), queryFn: () => api.generatedConfig(id) });
}

export function useScanKeys() {
  return useQuery({ queryKey: keys.keys, queryFn: () => api.scanKeys() });
}

export function usePaths() {
  return useQuery({ queryKey: keys.paths, queryFn: () => api.paths() });
}

/** Everything that depends on profiles.toml or the written files. */
function useInvalidateAll() {
  const client = useQueryClient();
  return () => client.invalidateQueries();
}

/** Changes are written right away; one toast says so (repeated saves replace it). */
export function toastSaved() {
  toast.success(m.toast_saved(), { id: "saved", description: m.toast_savedDetail() });
}

/** Writes run one after another, so a quick second click never works on outdated data. */
const writes = { id: "keybund-writes" };

type Change = (current: Profile) => Profile;

/**
 * Changes a key: `change` gets the current state from the backend, not the
 * one shown when the button was rendered, so two quick edits (e.g. removing
 * two folders) both survive.
 */
export function useUpdateProfile(id: string) {
  const invalidate = useInvalidateAll();
  return useMutation({
    scope: writes,
    mutationFn: async (change: Change) => {
      const current = (await api.loadProfiles()).profiles.find((v) => v.profile.id === id)?.profile;
      if (!current) throw new Error(t({ key: "error_profileNotFound", args: { id } }));
      return api.updateProfile(change(current));
    },
    onSuccess: toastSaved,
    onError: (e) => toast.error(errorMessage(e)),
    // Also after an error: the backend may have saved part of it.
    onSettled: invalidate,
  });
}

/**
 * Takes a use (folder, account, server) off a key. It happens at once, as a click on the bin says it
 * should – and the toast takes it back, so a slip of the mouse costs nothing.
 */
export function useRemoveUse(id: string) {
  const update = useUpdateProfile(id);
  return (name: string, remove: Change, restore: Change) =>
    update
      .mutateAsync(remove)
      .then(() =>
        toast.success(m.toast_removed({ name }), {
          id: "saved",
          description: m.toast_removedDetail(),
          action: { label: m.toast_undo(), onClick: () => update.mutate(restore) },
          duration: 10_000,
        }),
      )
      // The hook has shown the error.
      .catch(() => undefined);
}

export function useSetDefault() {
  const invalidate = useInvalidateAll();
  return useMutation({
    scope: writes,
    mutationFn: (id: string | null) => api.setDefaultProfile(id),
    onSuccess: toastSaved,
    onError: (e) => toast.error(errorMessage(e)),
    onSettled: invalidate,
  });
}

export function useCopyPublicKey() {
  return useMutation({
    mutationFn: ({ id, next = false }: { id: string; next?: boolean }) => api.copyPublicKey(id, next),
    onSuccess: () => toast.success(m.toast_pubkeyCopied()),
    onError: (e) => toast.error(errorMessage(e)),
  });
}

export function useTestConnection() {
  const client = useQueryClient();
  return useMutation({
    mutationFn: async ({ id, host, next = false }: { id: string; host?: string | null; next?: boolean }) => {
      await ensureHostKey(id, host ?? null);
      return api.testConnection(id, host ?? null, next);
    },
    onSettled: () => client.invalidateQueries({ queryKey: keys.profiles }),
  });
}

/** Opens a server in the terminal or file manager, once its host key is confirmed. */
export function useOpenServer() {
  return useMutation({
    mutationFn: async ({ id, host, how }: { id: string; host: string; how: OpenServer }) => {
      await ensureHostKey(id, host);
      return api.openServer(id, host, how);
    },
    onError: (e, { host, how }) => {
      // By hand only helps if no program could be started – not past a host key the user just declined.
      if (!(e instanceof ApiError && ["tool_missing", "tool_failed"].includes(e.kind))) {
        toast.error(errorMessage(e));
        return;
      }
      const command = how === "terminal" ? `ssh ${host}` : `sftp://${host}`;
      toast.error(errorMessage(e), {
        description: m.toast_openYourself({ command }),
        action: { label: m.toast_copy(), onClick: () => void navigator.clipboard?.writeText(command) },
        duration: 15_000,
      });
    },
  });
}

export function useApplyChanges() {
  const invalidate = useInvalidateAll();
  return useMutation({
    mutationFn: (diffs: string[]) => api.applyChanges(diffs),
    scope: writes,
    onSettled: invalidate,
  });
}

export function useFixDoctor() {
  const invalidate = useInvalidateAll();
  return useMutation({
    mutationFn: (fix: Fix) => api.fixDoctor(fix),
    scope: writes,
    onSettled: invalidate,
    onError: (e) => toast.error(errorMessage(e)),
  });
}

export function useCreateProject() {
  const invalidate = useInvalidateAll();
  return useMutation({
    mutationFn: ({ project, openPage }: { project: NewProject; openPage: boolean }) =>
      api.createProject(project, openPage),
    scope: writes,
    onSettled: invalidate,
  });
}

export function useArchiveProfile() {
  const invalidate = useInvalidateAll();
  return useMutation({
    mutationFn: (id: string) => api.archiveProfile(id),
    scope: writes,
    onSettled: invalidate,
    onError: (e) => toast.error(errorMessage(e)),
  });
}

export function useChangePassphrase() {
  return useMutation({
    mutationFn: (p: { id: string; old: string; new: string }) => api.changePassphrase(p.id, p.old, p.new),
    scope: writes,
  });
}

export function useRotateStart() {
  const invalidate = useInvalidateAll();
  return useMutation({
    mutationFn: ({ id, passphrase }: { id: string; passphrase: string | null }) => api.rotateStart(id, passphrase),
    scope: writes,
    onSettled: invalidate,
    onError: (e) => toast.error(errorMessage(e)),
  });
}

export function useRotateCancel() {
  const invalidate = useInvalidateAll();
  return useMutation({
    mutationFn: (id: string) => api.rotateCancel(id),
    scope: writes,
    onSettled: invalidate,
    onError: (e) => toast.error(errorMessage(e)),
  });
}

export function useRotateFinish() {
  const invalidate = useInvalidateAll();
  return useMutation({
    mutationFn: (id: string) => api.rotateFinish(id),
    scope: writes,
    onSettled: invalidate,
    onError: (e) => toast.error(errorMessage(e)),
  });
}

export function useRestoreProfile() {
  const invalidate = useInvalidateAll();
  return useMutation({
    mutationFn: (id: string) => api.restoreProfile(id),
    scope: writes,
    onSettled: invalidate,
    onError: (e) => toast.error(errorMessage(e)),
  });
}

export function useDeleteProfile() {
  const invalidate = useInvalidateAll();
  return useMutation({
    mutationFn: (id: string) => api.deleteProfile(id),
    scope: writes,
    onSettled: invalidate,
    onError: (e) => toast.error(errorMessage(e)),
  });
}

export function useHttpsRepos(id: string, enabled: boolean) {
  return useQuery({ queryKey: keys.httpsRepos(id), queryFn: () => api.httpsRepos(id), enabled });
}

/** Points remotes at ssh, so git uses the key there. */
export function useSwitchToSsh(id: string) {
  const client = useQueryClient();
  return useMutation({
    mutationFn: (repos: RepoRemote[]) => api.switchToSsh(id, repos),
    onSuccess: (done) => toast.success(m.https_switched({ n: done.length }), { description: m.https_switchedDetail() }),
    onError: (e) => toast.error(errorMessage(e)),
    onSettled: () => client.invalidateQueries({ queryKey: keys.httpsRepos(id) }),
  });
}

export function useImportProposals() {
  return useQuery({ queryKey: keys.importProposals, queryFn: () => api.importProposals() });
}

export function useImportSkipped() {
  return useQuery({ queryKey: keys.importSkipped, queryFn: () => api.importSkipped() });
}

export function useCleanupPreview() {
  return useQuery({ queryKey: keys.cleanup, queryFn: () => api.cleanupPreview() });
}

export function useImportProfiles() {
  const invalidate = useInvalidateAll();
  return useMutation({
    mutationFn: ({ chosen, removeOld }: { chosen: ImportProposal[]; removeOld: boolean }) =>
      api.importProfiles(chosen, removeOld),
    scope: writes,
    onSettled: invalidate,
  });
}

export function useExportSettings() {
  return useMutation({
    mutationFn: (path: string) => api.exportSettings(path),
    onSuccess: (_, path) => toast.success(m.transfer_exported(), { description: path }),
    onError: (e) => toast.error(errorMessage(e)),
  });
}

export function useTransferPreview(file: string) {
  return useQuery({ queryKey: keys.transfer(file), queryFn: () => api.transferPreview(file) });
}

export function useTransferImport() {
  const invalidate = useInvalidateAll();
  return useMutation({
    mutationFn: ({ file, ids }: { file: string; ids: string[] }) => api.transferImport(file, ids),
    scope: writes,
    onSettled: invalidate,
  });
}

export function useCleanupApply() {
  const invalidate = useInvalidateAll();
  return useMutation({
    mutationFn: (diffs: string[]) => api.cleanupApply(diffs),
    scope: writes,
    onSettled: invalidate,
  });
}

export function useInstallKey() {
  return useMutation({
    mutationFn: async ({ id, host, next = false }: { id: string; host: string; next?: boolean }) => {
      await ensureHostKey(id, host);
      return api.installKey(id, host, next);
    },
  });
}

export function useSettings() {
  return useQuery({ queryKey: keys.settings, queryFn: () => api.settings() });
}

const DAY = 24 * 60 * 60 * 1000;

/** The newer version, asked once a day – only if the user switched it on. */
export function useNewVersion(): string | null {
  const client = useQueryClient();
  const enabled = useSettings().data?.check_updates ?? false;
  const query = useQuery({
    queryKey: keys.update,
    queryFn: async () => {
      // Every saved change invalidates all queries; that must not ask GitHub each time.
      const last = client.getQueryData<{ version: string | null; at: number }>(keys.update);
      if (last && Date.now() - last.at < DAY) return last;
      return { version: await api.checkUpdate(), at: Date.now() };
    },
    enabled,
    refetchInterval: DAY,
    // Offline is no problem worth a message.
    retry: false,
  });
  return enabled ? (query.data?.version ?? null) : null;
}

/** Changes some settings on top of the current ones (a stale form never undoes another change). */
export function useUpdateSettings() {
  const client = useQueryClient();
  return useMutation({
    scope: writes,
    mutationFn: async (patch: Partial<Settings>) => api.updateSettings({ ...(await api.settings()), ...patch }),
    // Paths change the defaults of new keys, the switches the generated configs.
    onSettled: () => client.invalidateQueries(),
  });
}
