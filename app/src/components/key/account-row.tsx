import { ExternalLink, GitBranch, Trash2, Zap } from "lucide-react";
import { useState } from "react";
import { TestResult } from "@/components/key/test-result";
import { CloseButton, EditButton, UsageRow } from "@/components/key/usage-row";
import { Button } from "@/components/ui/button";
import type { HostEntry, LastTest, Profile } from "@/lib/bindings";
import { rich } from "@/lib/i18n";
import { openExternal } from "@/lib/open";
import { useCopyPublicKey, useTestConnection } from "@/lib/queries";
import { providerLabel } from "@/lib/utils";
import { m } from "@/paraglide/messages";

export function AccountRow({
  profile,
  host,
  addKeyUrl,
  lastTest,
  onEdit,
  onRemove,
}: {
  profile: Profile;
  host: HostEntry;
  addKeyUrl: string | null;
  lastTest: LastTest | null;
  onEdit: () => void;
  onRemove: () => void;
}) {
  const test = useTestConnection();
  const copy = useCopyPublicKey();
  // The pubkey was copied and the page opened: now it is the user's turn.
  const [pasting, setPasting] = useState(false);
  const name = host.alias ?? host.hostname;
  const provider = providerLabel(host.provider);
  const signs = host.provider === "github" && !!profile.git?.sign;
  const addKey = async () => {
    // Without the pubkey in the clipboard there is nothing to paste (the toast says why).
    const copied = await copy.mutateAsync({ id: profile.id }).then(
      () => true,
      () => false,
    );
    if (!copied) return;
    if (addKeyUrl) await openExternal(addKeyUrl);
    setPasting(true);
  };
  const testNow = () =>
    test.mutate({ id: profile.id, host: name }, { onSuccess: (r) => r.success && setPasting(false) });
  return (
    <UsageRow
      icon={<GitBranch aria-hidden className="size-4 text-muted-foreground" />}
      title={rich(m.account_title, {
        provider,
        name: <span className="font-mono font-normal text-secondary-foreground">{name}</span>,
      })}
      detail={
        !profile.archived &&
        (host.alias
          ? m.account_aliasDetail({ alias: host.alias, host: host.hostname, provider })
          : m.account_detail({ provider }))
      }
      actions={
        !profile.archived && (
          <>
            <Button variant="ghost" size="sm" onClick={addKey} title={m.account_addKeyHint({ provider })}>
              {m.usage_addKey()}
            </Button>
            <Button variant="ghost" size="sm" disabled={test.isPending} onClick={testNow}>
              <Zap aria-hidden />
              {m.usage_test()}
            </Button>
            <EditButton label={m.hostForm_edit({ name })} onClick={onEdit} />
            <Button variant="ghost" size="icon" aria-label={m.account_remove({ name })} onClick={onRemove}>
              <Trash2 aria-hidden />
            </Button>
          </>
        )
      }
    >
      {pasting && (
        <div
          role="status"
          className="relative flex flex-col gap-2 rounded-[10px] border border-border bg-background p-3.5 pr-10 text-[13px]"
        >
          <CloseButton label={m.account_closeHint()} onClick={() => setPasting(false)} />
          <span>
            <span className="font-medium">{m.account_copied()}</span>{" "}
            <span className="text-muted-foreground">{m.account_pasteHint({ provider, name: profile.name })}</span>
          </span>
          {signs && <span className="text-muted-foreground">{m.account_signingHint()}</span>}
          <span className="flex flex-wrap gap-2">
            <Button size="sm" onClick={testNow} disabled={test.isPending}>
              {m.account_doneTest()}
            </Button>
            {addKeyUrl && (
              <Button variant="ghost" size="sm" onClick={() => openExternal(addKeyUrl)}>
                <ExternalLink aria-hidden />
                {m.account_reopen()}
              </Button>
            )}
          </span>
        </div>
      )}
      <TestResult
        test={test}
        lastTest={lastTest}
        fix={
          pasting
            ? null
            : {
                text: m.account_fixText({ provider }),
                label: m.account_fixLabel({ provider }),
                onClick: addKey,
              }
        }
      />
    </UsageRow>
  );
}
