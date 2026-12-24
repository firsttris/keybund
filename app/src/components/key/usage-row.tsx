import { Pencil, X } from "lucide-react";
import { Button } from "@/components/ui/button";

export function EditButton({ label, onClick }: { label: string; onClick: () => void }) {
  return (
    <Button variant="ghost" size="icon" aria-label={label} title={label} onClick={onClick}>
      <Pencil aria-hidden />
    </Button>
  );
}

/** The × of a panel that a click opened: it closes again the same way. */
export function CloseButton({ label, onClick }: { label: string; onClick: () => void }) {
  return (
    <Button
      variant="ghost"
      size="icon"
      className="absolute top-1 right-1 size-7 text-muted-foreground"
      aria-label={label}
      onClick={onClick}
    >
      <X aria-hidden className="size-3.5" />
    </Button>
  );
}

export function UsageRow({
  icon,
  title,
  detail,
  actions,
  children,
}: {
  icon: React.ReactNode;
  title: React.ReactNode;
  /** What it means; an archived key has none, its uses are history. */
  detail?: React.ReactNode;
  actions?: React.ReactNode;
  children?: React.ReactNode;
}) {
  return (
    <li className="flex flex-col gap-3 rounded-lg bg-muted p-3">
      <div className="flex flex-wrap items-center gap-3">
        {icon}
        <div className="flex min-w-[200px] flex-1 flex-col gap-0.5">
          <span className="text-[13px] font-medium">{title}</span>
          {detail && <span className="text-xs leading-normal text-muted-foreground">{detail}</span>}
        </div>
        {actions && <div className="flex flex-wrap items-center gap-1">{actions}</div>}
      </div>
      {children}
    </li>
  );
}
