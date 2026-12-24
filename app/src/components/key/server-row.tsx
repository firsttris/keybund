import { Server, Trash2, Zap } from "lucide-react";
import { TestResult } from "@/components/key/test-result";
import { CloseButton, EditButton, UsageRow } from "@/components/key/usage-row";
import { OpenServer } from "@/components/open-server";
import { Button } from "@/components/ui/button";
import { Spinner } from "@/components/ui/spinner";
import { errorMessage } from "@/lib/api";
import type { HostEntry, LastTest, Profile } from "@/lib/bindings";
import { rich, t } from "@/lib/i18n";
import { useInstallKey, useTestConnection } from "@/lib/queries";
import { m } from "@/paraglide/messages";

export function ServerRow({
  profile,
  host,
  lastTest,
  onEdit,
  onRemove,
}: {
  profile: Profile;
  host: HostEntry;
  lastTest: LastTest | null;
  onEdit: () => void;
  onRemove: () => void;
}) {
  const install = useInstallKey();
  const test = useTestConnection();
  const name = host.alias ?? host.hostname;
  const result = install.data ?? null;
  const target = `${host.user ? `${host.user}@` : ""}${host.hostname}${host.port && host.port !== 22 ? `:${host.port}` : ""}`;
  // Test right after installing, so the row shows whether it worked.
  const installKey = () =>
    install.mutate(
      { id: profile.id, host: name },
      { onSuccess: (r) => r.success && test.mutate({ id: profile.id, host: name }) },
    );
  return (
    <UsageRow
      icon={<Server aria-hidden className="size-4 text-muted-foreground" />}
      title={rich(m.server_title, {
        name: <span className="font-mono font-normal text-secondary-foreground">{name}</span>,
      })}
      detail={
        <>
          {profile.archived ? target : m.server_detail({ name, target })}
          {host.proxy_jump && ` ${m.server_via({ jump: host.proxy_jump })}`}
        </>
      }
      actions={
        !profile.archived && (
          <>
            <OpenServer id={profile.id} name={name} />
            <Button variant="ghost" size="sm" disabled={install.isPending} onClick={installKey}>
              {install.isPending && <Spinner className="size-3" />}
              {m.usage_addKey()}
            </Button>
            <Button
              variant="ghost"
              size="sm"
              disabled={test.isPending}
              onClick={() => test.mutate({ id: profile.id, host: name })}
            >
              <Zap aria-hidden />
              {m.usage_test()}
            </Button>
            <EditButton label={m.hostForm_edit({ name })} onClick={onEdit} />
            <Button variant="ghost" size="icon" aria-label={m.server_remove({ name })} onClick={onRemove}>
              <Trash2 aria-hidden />
            </Button>
          </>
        )
      }
    >
      <div aria-live="polite" className="relative flex flex-col gap-1 pr-8 text-xs empty:hidden">
        {install.isPending && <span className="text-muted-foreground">{m.server_installing({ name })}</span>}
        {result && <span className={result.success ? "text-success" : "text-danger"}>{t(result.message)}</span>}
        {install.isError && <span className="text-danger">{errorMessage(install.error)}</span>}
        {(result || install.isError) && <CloseButton label={m.server_closeResult()} onClick={() => install.reset()} />}
      </div>
      <TestResult
        test={test}
        lastTest={lastTest}
        fix={{
          text: m.server_fixText({ name }),
          label: m.server_fixLabel({ name }),
          onClick: installKey,
          busy: install.isPending,
        }}
      />
    </UsageRow>
  );
}
