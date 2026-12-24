import { ArrowRight, Check, TriangleAlert } from "lucide-react";
import { Button } from "@/components/ui/button";
import type { ProfileView } from "@/lib/bindings";
import { useHttpsRepos, useSwitchToSsh } from "@/lib/queries";
import { m } from "@/paraglide/messages";

/** Repositories in this key's folders that go over HTTPS, where the key takes no part. */
export function HttpsRepos({ view }: { view: ProfileView }) {
  const { id, folders, archived } = view.profile;
  const repos = useHttpsRepos(id, folders.length > 0 && !archived).data ?? [];
  const change = useSwitchToSsh(id);
  if (repos.length === 0) return null;
  return (
    <section
      aria-labelledby="https-title"
      className="flex flex-col gap-2.5 rounded-lg border border-amber-500/40 bg-amber-500/5 p-3 text-[13px]"
    >
      <div className="flex flex-wrap items-center gap-3">
        <TriangleAlert aria-hidden className="size-4 shrink-0 text-amber-600 dark:text-amber-400" />
        <div className="flex min-w-[200px] flex-1 flex-col gap-0.5">
          <h3 id="https-title" className="m-0 text-[13px] font-medium">
            {m.https_title({ n: repos.length })}
          </h3>
          <span className="text-xs leading-normal text-muted-foreground">{m.https_text()}</span>
        </div>
        <Button
          variant="outline"
          size="sm"
          disabled={change.isPending}
          onClick={() => change.mutate(repos.map(({ path, remote }) => ({ path, remote })))}
        >
          <Check aria-hidden />
          {m.https_switch()}
        </Button>
      </div>
      <details>
        <summary className="cursor-pointer text-xs text-muted-foreground">{m.https_details()}</summary>
        <ul className="m-0 mt-2 flex list-none flex-col gap-2 p-0 font-mono text-xs [overflow-wrap:anywhere]">
          {repos.map((r) => (
            <li key={`${r.path} ${r.remote}`} className="flex flex-col gap-0.5">
              <span>
                {r.path} <span className="text-muted-foreground">({r.remote})</span>
              </span>
              <span className="flex flex-wrap items-center gap-1.5 text-muted-foreground">
                {r.url}
                <ArrowRight aria-hidden className="size-3 shrink-0" />
                {r.ssh_url}
              </span>
            </li>
          ))}
        </ul>
      </details>
    </section>
  );
}
