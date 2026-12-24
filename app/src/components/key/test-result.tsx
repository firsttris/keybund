import { Link } from "@tanstack/react-router";
import { Check, X } from "lucide-react";
import { CloseButton } from "@/components/key/usage-row";
import { ProbeDetails } from "@/components/probe-details";
import { Button } from "@/components/ui/button";
import { FieldError } from "@/components/ui/label";
import { Spinner } from "@/components/ui/spinner";
import { errorMessage } from "@/lib/api";
import type { HostEntry, LastTest, ProfileView } from "@/lib/bindings";
import { rich, t } from "@/lib/i18n";
import type { useTestConnection } from "@/lib/queries";
import { formatRelative } from "@/lib/utils";
import { m } from "@/paraglide/messages";

/** The one thing to do when the server does not know the key yet. */
type Fix = { text: string; label: string; onClick: () => void; busy?: boolean };

/** The stored result of the host's last test (also from the CLI or an earlier session). */
export function lastTestOf(view: ProfileView, host: HostEntry): LastTest | null {
  return view.host_tests.find((t) => t.host === (host.alias ?? host.hostname)) ?? null;
}

export function TestResult({
  test,
  fix,
  lastTest,
}: {
  test: ReturnType<typeof useTestConnection>;
  fix?: Fix | null;
  lastTest?: LastTest | null;
}) {
  if (test.isPending) return <Spinner label={m.test_running()} />;
  if (test.isError) return <FieldError>{errorMessage(test.error)}</FieldError>;
  const result = test.data;
  if (!result) {
    // Not tested in this session (or the result was closed): what the last test of this host said.
    if (!lastTest) return null;
    return (
      <span
        data-testid="last-test"
        className={`flex items-center gap-2 text-xs ${lastTest.success ? "text-muted-foreground" : "text-danger"}`}
      >
        {lastTest.success ? <Check aria-hidden className="size-3.5" /> : <X aria-hidden className="size-3.5" />}
        {m.test_last({ when: formatRelative(lastTest.at), result: t(lastTest.message) })}
      </span>
    );
  }
  return (
    <div aria-live="polite" className="relative flex flex-col gap-2 pr-8">
      <CloseButton label={m.test_close()} onClick={() => test.reset()} />
      <span
        className={`flex items-center gap-2 text-[13px] ${result.success ? "text-success" : "text-danger"}`}
        data-testid="connection-status"
      >
        {result.success ? <Check aria-hidden className="size-4" /> : <X aria-hidden className="size-4" />}
        {t(result.message)}
      </span>
      {result.key_rejected && fix && (
        <div className="flex flex-wrap items-center gap-3 rounded-[10px] border border-border bg-background p-3 text-[13px]">
          <span className="min-w-[220px] flex-1 text-muted-foreground">{fix.text}</span>
          <Button size="sm" onClick={fix.onClick} disabled={fix.busy}>
            {fix.busy && <Spinner className="size-3" />}
            {fix.label}
          </Button>
        </div>
      )}
      {result.other_key && (
        <div
          role="alert"
          className="flex flex-col gap-1.5 rounded-[10px] border border-amber-500/35 bg-amber-500/5 p-3.5 text-[13px]"
        >
          <span className="font-medium">{m.test_otherKeyTitle()}</span>
          <span className="text-muted-foreground">
            {rich(m.test_otherKeyText, { key: <span className="font-mono">{result.used_key}</span> })}
          </span>
          <span className="flex gap-3">
            <Link to="/import" className="font-medium text-foreground">
              {m.test_takeOverConfig()}
            </Link>
            <Link to="/doctor" className="text-foreground">
              {m.home_toDoctor()}
            </Link>
          </span>
        </div>
      )}
      <ProbeDetails result={result} />
    </div>
  );
}
