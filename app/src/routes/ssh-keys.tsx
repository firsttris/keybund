import { Link } from "@tanstack/react-router";
import { Card } from "@/components/ui/card";
import { FieldError } from "@/components/ui/label";
import { Spinner } from "@/components/ui/spinner";
import { errorMessage } from "@/lib/api";
import { rich } from "@/lib/i18n";
import { useProfiles, useScanKeys } from "@/lib/queries";
import { formatAge } from "@/lib/utils";
import { m } from "@/paraglide/messages";

/** Every key pair in ~/.ssh: which ones Keybund uses, and the others to take over. */
export function SshKeysPage() {
  const profiles = useProfiles();
  const keys = useScanKeys();
  const names = Object.fromEntries((profiles.data?.profiles ?? []).map((p) => [p.profile.id, p.profile.name]));
  return (
    <>
      <div className="flex flex-col gap-1.5">
        <h1 className="m-0 text-[22px] font-semibold tracking-tight">{m.settings_keysTitle()}</h1>
        <p className="m-0 max-w-[720px] leading-normal text-muted-foreground">
          {rich(m.settings_keysHint, {
            link: (
              <Link to="/import" className="text-foreground">
                {m.settings_keysHintLink()}
              </Link>
            ),
          })}
        </p>
      </div>
      {keys.isPending && <Spinner />}
      {keys.isError && <FieldError>{errorMessage(keys.error)}</FieldError>}
      {keys.data?.length === 0 && <p className="m-0 text-muted-foreground">{m.sshKeys_none()}</p>}
      {!!keys.data?.length && (
        <Card className="max-w-[960px]">
          <ul aria-label={m.settings_keysTitle()} className="-my-3 m-0 flex list-none flex-col p-0">
            {keys.data.map((k) => (
              <li
                key={k.key.path}
                className="flex flex-wrap items-center gap-3 border-b border-border-subtle py-3 last:border-b-0"
              >
                <div className="flex min-w-0 flex-1 flex-col gap-0.5">
                  <span className="font-mono text-[13px]">{k.key.path}</span>
                  <span className="truncate font-mono text-xs text-muted-foreground">
                    {k.key.fingerprint} {k.key.comment ? `· ${k.key.comment}` : ""}{" "}
                    {k.key.age_days != null ? `· ${formatAge(k.key.age_days)}` : ""}
                  </span>
                </div>
                {k.used_by ? (
                  <Link to="/profile/$id" params={{ id: k.used_by }} className="text-xs text-muted-foreground">
                    {m.settings_usedBy({ name: names[k.used_by] ?? k.used_by })}
                  </Link>
                ) : (
                  <Link to="/new" search={{ key: k.key.path }} className="text-[13px] font-medium text-foreground">
                    {m.settings_takeOver()}
                  </Link>
                )}
              </li>
            ))}
          </ul>
        </Card>
      )}
    </>
  );
}
