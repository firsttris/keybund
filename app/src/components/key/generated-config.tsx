import { Spinner } from "@/components/ui/spinner";
import { useGeneratedConfig } from "@/lib/queries";
import { m } from "@/paraglide/messages";

/** What a generated file does, in one sentence. */
function explainFile(path: string): string {
  if (path.endsWith("keybund.conf")) return m.config_explainSsh();
  if (path.endsWith("index.gitconfig")) return m.config_explainIndex();
  if (path.endsWith(".gitconfig")) return m.config_explainKey();
  return "";
}

export function GeneratedConfig({ id, archived }: { id: string; archived: boolean }) {
  const { data, isPending } = useGeneratedConfig(id);
  if (isPending) return <Spinner />;
  if (archived) {
    return <p className="m-0 max-w-[760px] text-[13px] leading-normal text-muted-foreground">{m.config_archived()}</p>;
  }
  return (
    <div className="flex flex-col gap-4">
      <p className="m-0 max-w-[760px] text-[13px] leading-normal text-muted-foreground">{m.config_intro()}</p>
      {data?.map((f) => (
        <section key={f.path} className="overflow-hidden rounded-xl border border-border bg-card">
          <div className="flex items-center justify-between gap-3 border-b border-border px-4 py-3">
            <span className="flex min-w-0 flex-col gap-0.5">
              <span className="font-mono text-[12.5px] text-secondary-foreground">{f.path}</span>
              <span className="text-xs text-muted-foreground">{explainFile(f.path)}</span>
            </span>
            <span className="shrink-0 text-xs text-muted-foreground">
              {f.excerpt ? m.config_excerpt() : m.config_managed()}
            </span>
          </div>
          <pre className="m-0 overflow-x-auto p-4 font-mono text-[13px] leading-[1.7] text-secondary-foreground">
            {f.content.trimEnd()}
          </pre>
        </section>
      ))}
    </div>
  );
}
