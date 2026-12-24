import { cn } from "@/lib/utils";

export type RadioCard<T extends string> = { value: T; title: string; text: string; mono?: boolean };

/** A choice of a few cards, each a radio button styled as a whole. */
export function RadioCards<T extends string>({
  label,
  options,
  value,
  onChange,
}: {
  label: string;
  options: RadioCard<T>[];
  value: T;
  onChange: (value: T) => void;
}) {
  return (
    <div role="radiogroup" aria-label={label} className="grid grid-cols-[repeat(auto-fit,minmax(220px,1fr))] gap-3">
      {options.map((o) => (
        // biome-ignore lint/a11y/useSemanticElements: a card that acts as a radio button, styled as a whole
        <button
          key={o.value}
          type="button"
          role="radio"
          aria-checked={value === o.value}
          onClick={() => onChange(o.value)}
          className={cn(
            "flex gap-3 rounded-[10px] border p-4 text-left",
            value === o.value ? "border-foreground bg-muted" : "border-border bg-transparent",
          )}
        >
          <span
            className={cn(
              "mt-px size-[18px] shrink-0 rounded-full border",
              value === o.value ? "border-[5px] border-foreground" : "border-zinc-400 dark:border-zinc-600",
            )}
          />
          <span className="flex min-w-0 flex-col gap-1">
            <span className="font-medium">{o.title}</span>
            <span className={cn("text-[12.5px] text-muted-foreground", o.mono && "font-mono break-all")}>{o.text}</span>
          </span>
        </button>
      ))}
    </div>
  );
}
