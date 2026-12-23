import { Link } from "@tanstack/react-router";
import { AlertTriangle, Check, FileUp, KeyRound } from "lucide-react";
import { useState } from "react";
import { ColorDot } from "@/components/color-dot";
import { Badge } from "@/components/ui/badge";
import { Button } from "@/components/ui/button";
import { Card, CardHeader, CardTitle } from "@/components/ui/card";
import { FieldError } from "@/components/ui/label";
import { Spinner } from "@/components/ui/spinner";
import { errorMessage } from "@/lib/api";
import type { TransferItem, Transferred } from "@/lib/bindings";
import { useProfiles, useTransferImport, useTransferPreview } from "@/lib/queries";
import { pickExportFile } from "@/lib/tauri";
import { hostLabel } from "@/lib/utils";
import { m } from "@/paraglide/messages";

/** Imports the entries another computer exported in its settings. */
export function TransferPage() {
  const [file, setFile] = useState<string | null>(null);
  const [done, setDone] = useState<Transferred | null>(null);
  const choose = async () => {
    const picked = await pickExportFile();
    if (!picked) return;
    setDone(null);
    setFile(picked);
  };
  return (
    <>
      <div className="flex flex-col gap-1.5">
        <h1 className="m-0 text-[22px] font-semibold tracking-tight">{m.transfer_pageTitle()}</h1>
        <p className="m-0 max-w-[720px] leading-normal text-muted-foreground">{m.transfer_pageIntro()}</p>
      </div>
      <div className="flex flex-wrap items-center gap-3">
        <Button variant={file ? "outline" : "default"} onClick={choose}>
          <FileUp aria-hidden />
          {m.transfer_choose()}
        </Button>
        {file && <span className="font-mono text-[13px] text-muted-foreground">{file}</span>}
      </div>
      {done && <Done done={done} />}
      {file && !done && <Entries key={file} file={file} onDone={setDone} />}
    </>
  );
}

function Entries({ file, onDone }: { file: string; onDone: (d: Transferred) => void }) {
  const preview = useTransferPreview(file);
  const run = useTransferImport();
  const [chosen, setChosen] = useState<Record<string, boolean>>({});
  if (preview.isPending) return <Spinner />;
  if (preview.isError) return <FieldError>{errorMessage(preview.error)}</FieldError>;
  // New entries come along by themselves; replacing one that is here has to be chosen.
  const isChosen = (i: TransferItem) => i.state !== "same" && (chosen[i.profile.id] ?? i.state === "new");
  const ids = preview.data.filter(isChosen).map((i) => i.profile.id);
  if (preview.data.every((i) => i.state === "same")) {
    return (
      <p role="status" className="m-0 flex items-center gap-2 text-success">
        <Check aria-hidden className="size-4" />
        {m.transfer_nothingNew()}
      </p>
    );
  }
  return (
    <section aria-label={m.transfer_items()} className="flex flex-col gap-4">
      <div className="grid grid-cols-[repeat(auto-fit,minmax(320px,1fr))] gap-4">
        {preview.data.map((i) => (
          <Entry
            key={i.profile.id}
            item={i}
            checked={isChosen(i)}
            onChange={(on) => setChosen((c) => ({ ...c, [i.profile.id]: on }))}
          />
        ))}
      </div>
      {run.isError && <FieldError>{errorMessage(run.error)}</FieldError>}
      <Button
        className="self-start"
        disabled={ids.length === 0 || run.isPending}
        onClick={() => run.mutate({ file, ids }, { onSuccess: onDone })}
      >
        {run.isPending && <Spinner className="size-3.5" />}
        {m.transfer_button({ n: ids.length })}
      </Button>
    </section>
  );
}

function Entry({ item, checked, onChange }: { item: TransferItem; checked: boolean; onChange: (on: boolean) => void }) {
  const { profile, state } = item;
  const badge = {
    new: <Badge variant="success">{m.transfer_new()}</Badge>,
    same: <Badge variant="muted">{m.transfer_same()}</Badge>,
    different: <Badge variant="warning">{m.transfer_different()}</Badge>,
  }[state];
  return (
    <Card aria-label={profile.name} className={state === "same" ? "opacity-60" : ""}>
      <CardHeader>
        <label className="flex items-center gap-2.5">
          <input
            type="checkbox"
            checked={checked}
            disabled={state === "same"}
            onChange={(e) => onChange(e.target.checked)}
            aria-label={m.transfer_take({ name: profile.name })}
          />
          <ColorDot color={profile.color} className="size-2.5" />
          <CardTitle>{profile.name}</CardTitle>
        </label>
        {badge}
      </CardHeader>
      <div className="flex items-center gap-2 text-[13px]">
        <KeyRound aria-hidden className="size-4 text-muted-foreground" />
        <span className="font-mono">{profile.key.path}</span>
      </div>
      <ul className="m-0 flex list-none flex-col gap-1 p-0 text-[13px] text-muted-foreground">
        {profile.folders.map((f) => (
          <li key={f} className="font-mono">
            {f}
          </li>
        ))}
        {profile.hosts.map((h) => (
          <li key={`${h.alias}-${h.hostname}`}>
            <span className="font-mono text-foreground">{h.alias ?? h.hostname}</span> {hostLabel(h)}
          </li>
        ))}
      </ul>
      {!item.key_exists && (
        <p className="m-0 flex items-start gap-2 text-xs text-warning">
          <AlertTriangle aria-hidden className="mt-px size-3.5 shrink-0" />
          {m.transfer_keyMissing({ path: profile.key.path })}
        </p>
      )}
    </Card>
  );
}

function Done({ done }: { done: Transferred }) {
  const profiles = useProfiles();
  const name = (id: string) => profiles.data?.profiles.find((p) => p.profile.id === id)?.profile.name ?? id;
  return (
    <div
      role="status"
      className="flex flex-col gap-2 rounded-[10px] border border-emerald-500/30 bg-emerald-500/5 p-4 text-[13px]"
    >
      <span className="flex items-center gap-2 font-medium text-success">
        <Check aria-hidden className="size-4" />
        {m.transfer_done({ n: done.ids.length })}
      </span>
      {done.missing_keys.length > 0 && (
        <>
          <span>{m.transfer_copyKeys()}</span>
          <ul className="m-0 flex list-none flex-col gap-1 p-0 font-mono text-xs">
            {done.missing_keys.map((k) => (
              <li key={k}>{k}</li>
            ))}
          </ul>
          <span className="text-muted-foreground">{m.transfer_permissions()}</span>
        </>
      )}
      <span className="flex flex-wrap gap-x-4 gap-y-1">
        {done.ids.map((id) => (
          <Link key={id} to="/profile/$id" params={{ id }} className="font-medium text-foreground">
            {m.import_open({ name: name(id) })}
          </Link>
        ))}
        <Link to="/doctor" className="text-foreground">
          {m.import_checkDoctor()}
        </Link>
      </span>
    </div>
  );
}
