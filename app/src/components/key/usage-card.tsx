import { useNavigate } from "@tanstack/react-router";
import { Folder, GitBranch, Server, Star, Trash2 } from "lucide-react";
import { useState } from "react";
import { HostForm } from "@/components/host-form";
import { AccountRow } from "@/components/key/account-row";
import { FolderForm } from "@/components/key/folder-form";
import { HttpsRepos } from "@/components/key/https-repos";
import { ServerRow } from "@/components/key/server-row";
import { lastTestOf } from "@/components/key/test-result";
import { EditButton, UsageRow } from "@/components/key/usage-row";
import { Button } from "@/components/ui/button";
import { Card, CardDescription, CardTitle } from "@/components/ui/card";
import { FieldError } from "@/components/ui/label";
import { errorMessage } from "@/lib/api";
import type { HostEntry, ProfileView } from "@/lib/bindings";
import { gitAccounts, type Purpose, servers } from "@/lib/categories";
import { useRemoveUse, useSetDefault, useUpdateProfile } from "@/lib/queries";
import { insertAt } from "@/lib/utils";
import { m } from "@/paraglide/messages";

const mono = "font-mono text-[13px]";

type Adding = Purpose | null;

const sameHost = (a: HostEntry, b: HostEntry) =>
  a.provider === b.provider && a.hostname === b.hostname && a.alias === b.alias;

/** The heart of the page: everything this key is used for, in one list. */
export function UsageCard({ view, add }: { view: ProfileView; add?: Purpose }) {
  const { profile } = view;
  const update = useUpdateProfile(profile.id);
  const setDefault = useSetDefault();
  const navigate = useNavigate();
  const [adding, showForm] = useState<Adding>(view.profile.archived ? null : (add ?? null));
  const setAdding = (next: Adding) => {
    showForm(next);
    // Changing the tab mounts this card anew: an `add` left in the address would open the form again.
    if (add) void navigate({ to: ".", search: {}, replace: true });
  };
  /** The folder or host whose row is a form right now. */
  const [editing, setEditing] = useState<string | HostEntry | null>(null);
  const accounts = gitAccounts(profile);
  const serverList = servers(profile);
  const empty = profile.folders.length === 0 && profile.hosts.length === 0 && !view.is_default;
  const removeUse = useRemoveUse(profile.id);
  const removeHost = (h: HostEntry) => {
    const at = profile.hosts.findIndex((x) => sameHost(x, h));
    return removeUse(
      h.alias ?? h.hostname,
      (p) => ({ ...p, hosts: p.hosts.filter((x) => !sameHost(x, h)) }),
      (p) => (p.hosts.some((x) => sameHost(x, h)) ? p : { ...p, hosts: insertAt(p.hosts, at, h) }),
    );
  };
  const removeFolder = (folder: string) => {
    const at = profile.folders.indexOf(folder);
    return removeUse(
      folder,
      (p) => ({ ...p, folders: p.folders.filter((x) => x !== folder) }),
      (p) => (p.folders.includes(folder) ? p : { ...p, folders: insertAt(p.folders, at, folder) }),
    );
  };
  const addHost = (host: HostEntry) =>
    update.mutate((p) => ({ ...p, hosts: [...p.hosts, host] }), { onSuccess: () => setAdding(null) });
  const changeHost = (old: HostEntry, host: HostEntry) =>
    update.mutate((p) => ({ ...p, hosts: p.hosts.map((x) => (sameHost(x, old) ? host : x)) }), {
      onSuccess: () => setEditing(null),
    });
  const edit = (what: string | HostEntry) => {
    update.reset();
    setAdding(null);
    setEditing(what);
  };
  const isEdited = (h: HostEntry) => editing !== null && typeof editing !== "string" && sameHost(editing, h);
  const hostForm = (kind: "git" | "server", h: HostEntry) => (
    <li key={`edit-${h.alias ?? h.hostname}`}>
      <HostForm
        kind={kind}
        initial={h}
        saving={update.isPending}
        onCancel={() => setEditing(null)}
        onSave={(next) => changeHost(h, next)}
      />
    </li>
  );

  return (
    <Card className="col-span-full" aria-labelledby="usage-title">
      <CardTitle id="usage-title">{m.usage_title()}</CardTitle>
      <CardDescription>{profile.archived ? m.usage_introArchived() : m.usage_intro()}</CardDescription>

      {empty && !adding && !profile.archived && (
        <EmptyUsage onPick={setAdding} canDefault onDefault={() => setDefault.mutate(profile.id)} />
      )}

      {!empty && (
        <ul aria-label={m.usage_list()} className="m-0 flex list-none flex-col gap-2 p-0">
          {view.is_default && (
            <UsageRow
              icon={<Star aria-hidden className="size-4 text-amber-500 dark:text-amber-400" />}
              title={m.usage_defaultForGit()}
              detail={m.usage_defaultDetail()}
              actions={
                !profile.archived && (
                  <Button variant="ghost" size="sm" onClick={() => setDefault.mutate(null)}>
                    {m.usage_unsetDefault()}
                  </Button>
                )
              }
            />
          )}
          {profile.folders.map((f) =>
            editing === f ? (
              <li key={f}>
                <FolderForm profile={profile} initial={f} onDone={() => setEditing(null)} />
              </li>
            ) : (
              <UsageRow
                key={f}
                icon={<Folder aria-hidden className="size-4 text-muted-foreground" />}
                title={<span className={mono}>{f}</span>}
                detail={!profile.archived && m.usage_folderDetail()}
                actions={
                  !profile.archived && (
                    <>
                      <EditButton label={m.usage_editFolder({ folder: f })} onClick={() => edit(f)} />
                      <Button
                        variant="ghost"
                        size="icon"
                        aria-label={m.usage_removeFolder({ folder: f })}
                        onClick={() => removeFolder(f)}
                      >
                        <Trash2 aria-hidden />
                      </Button>
                    </>
                  )
                }
              />
            ),
          )}
          {accounts.map((h) =>
            isEdited(h) ? (
              hostForm("git", h)
            ) : (
              <AccountRow
                key={`a-${h.alias ?? h.hostname}`}
                profile={profile}
                host={h}
                addKeyUrl={view.add_key_urls.find((l) => l.host === h.hostname)?.url ?? null}
                lastTest={lastTestOf(view.host_tests, h)}
                onEdit={() => edit(h)}
                onRemove={() => removeHost(h)}
              />
            ),
          )}
          {serverList.map((h) =>
            isEdited(h) ? (
              hostForm("server", h)
            ) : (
              <ServerRow
                key={`s-${h.alias ?? h.hostname}`}
                profile={profile}
                host={h}
                lastTest={lastTestOf(view.host_tests, h)}
                onEdit={() => edit(h)}
                onRemove={() => removeHost(h)}
              />
            ),
          )}
        </ul>
      )}

      <HttpsRepos view={view} />

      {adding === "folder" && <FolderForm profile={profile} onDone={() => setAdding(null)} />}
      {adding === "git" && (
        <HostForm kind="git" saving={update.isPending} onCancel={() => setAdding(null)} onSave={addHost} />
      )}
      {adding === "server" && (
        <HostForm kind="server" saving={update.isPending} onCancel={() => setAdding(null)} onSave={addHost} />
      )}

      {!empty && !adding && !editing && !profile.archived && (
        <div className="flex flex-wrap items-center gap-2">
          <span className="text-[13px] text-muted-foreground">{m.usage_add()}</span>
          <Button variant="outline" size="sm" onClick={() => setAdding("folder")}>
            <Folder aria-hidden />
            {m.usage_folder()}
          </Button>
          <Button variant="outline" size="sm" onClick={() => setAdding("git")}>
            <GitBranch aria-hidden />
            {m.usage_account()}
          </Button>
          <Button variant="outline" size="sm" onClick={() => setAdding("server")}>
            <Server aria-hidden />
            {m.usage_server()}
          </Button>
          {!view.is_default && (
            <Button variant="ghost" size="sm" onClick={() => setDefault.mutate(profile.id)}>
              <Star aria-hidden />
              {m.usage_makeDefault()}
            </Button>
          )}
        </div>
      )}
      {update.isError && <FieldError>{errorMessage(update.error)}</FieldError>}
    </Card>
  );
}

function EmptyUsage({
  onPick,
  canDefault,
  onDefault,
}: {
  onPick: (a: Adding) => void;
  canDefault: boolean;
  onDefault: () => void;
}) {
  const tiles: { kind: Adding; icon: React.ReactNode; title: string; text: string }[] = [
    {
      kind: "folder",
      icon: <Folder aria-hidden className="size-5" />,
      title: m.usage_folder(),
      text: m.usage_folderTile(),
    },
    {
      kind: "git",
      icon: <GitBranch aria-hidden className="size-5" />,
      title: m.usage_account(),
      text: m.usage_accountTile(),
    },
    {
      kind: "server",
      icon: <Server aria-hidden className="size-5" />,
      title: m.usage_server(),
      text: m.usage_serverTile(),
    },
  ];
  return (
    <div className="flex flex-col gap-3">
      <div className="grid grid-cols-[repeat(auto-fit,minmax(200px,1fr))] gap-3">
        {tiles.map((t) => (
          <button
            key={t.kind}
            type="button"
            onClick={() => onPick(t.kind)}
            className="flex gap-3 rounded-[10px] border border-border bg-transparent p-4 text-left hover:border-zinc-400 dark:hover:border-zinc-500"
          >
            <span className="mt-0.5 text-muted-foreground">{t.icon}</span>
            <span className="flex flex-col gap-1">
              <span className="font-medium">{t.title}</span>
              <span className="text-[12.5px] text-muted-foreground">{t.text}</span>
            </span>
          </button>
        ))}
      </div>
      {canDefault && (
        <button
          type="button"
          className="self-start text-[13px] text-muted-foreground underline-offset-2 hover:underline"
          onClick={onDefault}
        >
          {m.usage_orDefault()}
        </button>
      )}
    </div>
  );
}
