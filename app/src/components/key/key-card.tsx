import { Copy, KeyRound } from "lucide-react";
import { PassphraseForm } from "@/components/key/passphrase-form";
import { RotateStart } from "@/components/key/rotate-start";
import { Badge } from "@/components/ui/badge";
import { Button } from "@/components/ui/button";
import { Card, CardHeader, CardTitle } from "@/components/ui/card";
import type { ProfileView } from "@/lib/bindings";
import { rich } from "@/lib/i18n";
import { formatAge, formatDate } from "@/lib/utils";
import { m } from "@/paraglide/messages";

const mono = "font-mono text-[13px]";

export function KeyCard({ view, onCopy }: { view: ProfileView; onCopy: () => void }) {
  const { key } = view;
  // Nothing to keep up: an archived key is neither used nor replaced.
  const { archived } = view.profile;
  return (
    <Card className="col-span-full" aria-labelledby="key-title">
      <CardHeader>
        <div className="flex items-center gap-2.5">
          <KeyRound aria-hidden className="size-[18px] text-muted-foreground" />
          <CardTitle id="key-title">{m.keyCard_title()}</CardTitle>
        </div>
        <div className="flex flex-wrap gap-1.5">
          {!key.private_exists ? (
            <Badge variant="danger">{m.keyCard_missing()}</Badge>
          ) : !archived && key.age_days != null && key.age_days > 730 ? (
            <Badge variant="warning">{m.keyCard_old()}</Badge>
          ) : null}
          {key.private_exists && !archived && view.in_agent === true && (
            <Badge variant="success">{m.keyCard_inAgent()}</Badge>
          )}
          {key.private_exists && !archived && view.in_agent === false && (
            <Badge variant="muted" title={m.keyCard_notInAgentHint()}>
              {m.keyCard_notInAgent()}
            </Badge>
          )}
        </div>
      </CardHeader>
      <p className="m-0 text-[13px] leading-normal text-muted-foreground">{m.keyCard_intro()}</p>
      <details className="group">
        <summary className="cursor-pointer text-[13px] text-muted-foreground select-none hover:text-foreground">
          {m.keyCard_show()}
        </summary>
        <div className="mt-3 flex flex-col gap-4">
          <p className="m-0 text-[13px] leading-normal text-muted-foreground">
            {rich(m.keyCard_explain, {
              public: <span className="text-foreground">{m.keyCard_publicPart()}</span>,
              private: <span className="text-foreground">{m.keyCard_privatePart()}</span>,
              path: <span className="font-mono">{key.path}</span>,
            })}
          </p>
          {key.public_key && (
            <div className="flex items-center gap-2 rounded-lg border border-border bg-background py-1 pr-1 pl-3.5">
              <code
                data-testid="public-key"
                className="min-w-0 flex-1 truncate font-mono text-[12.5px] text-secondary-foreground"
              >
                {key.public_key}
              </code>
              <Button
                aria-label={m.key_copyPubkey()}
                size="icon"
                variant="secondary"
                onClick={onCopy}
                disabled={view.profile.archived}
              >
                <Copy aria-hidden />
              </Button>
            </div>
          )}
          <dl className="m-0 grid grid-cols-[repeat(auto-fit,minmax(180px,1fr))] gap-4">
            {[
              [m.keyCard_type(), key.key_type?.replace("ssh-", "") ?? "–", true],
              [m.keyCard_file(), key.path, true],
              [m.keyCard_fingerprint(), key.fingerprint ?? "–", true],
              [
                m.keyCard_created(),
                key.created ? `${formatDate(key.created)} · ${formatAge(key.age_days)}` : "–",
                false,
              ],
            ].map(([label, value, isMono]) => (
              <div key={label as string} className="flex min-w-0 flex-col gap-1">
                <dt className="text-xs text-muted-foreground">{label}</dt>
                <dd className={isMono ? `${mono} m-0 break-all` : "m-0 text-[13px]"}>{value}</dd>
              </div>
            ))}
          </dl>
        </div>
      </details>
      {!archived && (
        <div className="flex flex-wrap items-start gap-2">
          {key.private_exists && <PassphraseForm id={view.profile.id} />}
          {!view.rotation && <RotateStart id={view.profile.id} />}
        </div>
      )}
    </Card>
  );
}
