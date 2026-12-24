import { Check, ClipboardCopy, ExternalLink, RefreshCw, X } from "lucide-react";
import { toast } from "sonner";
import { lastTestOf } from "@/components/key/test-result";
import { Button } from "@/components/ui/button";
import { Card, CardDescription, CardTitle } from "@/components/ui/card";
import {
  AlertDialog,
  AlertDialogAction,
  AlertDialogCancel,
  AlertDialogContent,
  AlertDialogDescription,
  AlertDialogFooter,
  AlertDialogTitle,
  AlertDialogTrigger,
} from "@/components/ui/dialog";
import { FieldError } from "@/components/ui/label";
import { Spinner } from "@/components/ui/spinner";
import { errorMessage } from "@/lib/api";
import type { HostEntry, LastTest, ProfileView } from "@/lib/bindings";
import { t } from "@/lib/i18n";
import { openExternal } from "@/lib/open";
import { useCopyPublicKey, useInstallKey, useRotateCancel, useRotateFinish, useTestConnection } from "@/lib/queries";
import { providerLabel } from "@/lib/utils";
import { m } from "@/paraglide/messages";

/** A key replacement in progress: where the new key works already, and the switch at the end. */
export function RotationCard({ view }: { view: ProfileView }) {
  const { id, name, hosts } = view.profile;
  const finish = useRotateFinish();
  const cancel = useRotateCancel();
  if (!view.rotation) return null;
  const tests = view.rotation.host_tests;
  const open = hosts.filter((h) => !lastTestOf(tests, h)?.success);
  const done = () =>
    finish.mutate(id, {
      onSuccess: (r) =>
        toast.success(m.rotate_done({ name }), {
          description: r.remove_key_urls.length ? m.rotate_removeOld({ url: r.remove_key_urls[0] }) : r.key_path,
          duration: 15_000,
        }),
    });
  const busy = finish.isPending || cancel.isPending;
  return (
    <Card className="col-span-full" aria-labelledby="rotate-title">
      <CardTitle id="rotate-title" className="flex items-center gap-2">
        <RefreshCw aria-hidden className="size-[18px] text-muted-foreground" />
        {m.rotate_title()}
      </CardTitle>
      <CardDescription>{m.rotate_intro({ path: view.rotation.key.path })}</CardDescription>
      {hosts.length > 0 && (
        <ul aria-label={m.rotate_places()} className="m-0 flex list-none flex-col gap-2 p-0">
          {hosts.map((h) => (
            <Place key={h.alias ?? h.hostname} view={view} host={h} last={lastTestOf(tests, h)} />
          ))}
        </ul>
      )}
      <div className="flex flex-wrap items-center gap-2">
        {open.length === 0 ? (
          <Button onClick={done} disabled={busy}>
            {m.rotate_finish()}
          </Button>
        ) : (
          <AlertDialog>
            <AlertDialogTrigger asChild>
              <Button variant="outline" disabled={busy}>
                {m.rotate_finish()}
              </Button>
            </AlertDialogTrigger>
            <AlertDialogContent>
              <AlertDialogTitle>{m.rotate_confirmTitle()}</AlertDialogTitle>
              <AlertDialogDescription>
                {m.rotate_confirmText({ hosts: open.map((h) => h.alias ?? h.hostname).join(", ") })}
              </AlertDialogDescription>
              <AlertDialogFooter>
                <AlertDialogCancel>{m.common_cancel()}</AlertDialogCancel>
                <AlertDialogAction onClick={done}>{m.rotate_finishAnyway()}</AlertDialogAction>
              </AlertDialogFooter>
            </AlertDialogContent>
          </AlertDialog>
        )}
        <Button variant="ghost" disabled={busy} onClick={() => cancel.mutate(id)}>
          {m.rotate_cancel()}
        </Button>
        <span className="text-xs text-muted-foreground">{m.rotate_later()}</span>
      </div>
    </Card>
  );
}

/** An account or server the new key has to be added to. */
function Place({ view, host, last }: { view: ProfileView; host: HostEntry; last: LastTest | null }) {
  const { id } = view.profile;
  const name = host.alias ?? host.hostname;
  const isGit = host.provider !== "generic";
  const url = view.add_key_urls.find((l) => l.host === host.hostname)?.url;
  const test = useTestConnection();
  const install = useInstallKey();
  const copy = useCopyPublicKey();
  const testNow = () => test.mutate({ id, host: name, next: true });
  const add = () => {
    if (!isGit) {
      install.mutate({ id, host: name, next: true }, { onSuccess: (r) => r.success && testNow() });
      return;
    }
    copy.mutate({ id, next: true }, { onSuccess: () => url && openExternal(url) });
  };
  const busy = test.isPending || install.isPending;
  const failed = install.data && !install.data.success ? t(install.data.message) : null;
  const error = test.error ?? install.error;
  return (
    <li className="flex flex-col gap-1.5 rounded-[10px] border border-border p-3 text-[13px]">
      <div className="flex flex-wrap items-center gap-2">
        {last?.success ? (
          <Check aria-hidden className="size-4 text-success" />
        ) : (
          <span aria-hidden className="mx-0.5 size-3 rounded-full border border-zinc-400 dark:border-zinc-600" />
        )}
        <span className="min-w-[160px] flex-1">
          {isGit && `${providerLabel(host.provider)} `}
          <span className="font-mono">{name}</span>
        </span>
        {busy && <Spinner className="size-3" />}
        {!last?.success && (
          <Button variant="outline" size="sm" onClick={add} disabled={busy}>
            {isGit ? <ClipboardCopy aria-hidden /> : null}
            {isGit ? m.rotate_copyAndOpen() : m.rotate_install()}
            {isGit && url ? <ExternalLink aria-hidden /> : null}
          </Button>
        )}
        <Button variant="ghost" size="sm" onClick={testNow} disabled={busy}>
          {m.usage_test()}
        </Button>
      </div>
      <div aria-live="polite" className="text-xs empty:hidden">
        {error ? (
          <FieldError>{errorMessage(error)}</FieldError>
        ) : failed ? (
          <span className="text-danger">{failed}</span>
        ) : last ? (
          <span className={last.success ? "text-success" : "flex items-center gap-1.5 text-danger"}>
            {!last.success && <X aria-hidden className="size-3.5" />}
            {t(last.message)}
          </span>
        ) : null}
      </div>
    </li>
  );
}
