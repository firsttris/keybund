import { RefreshCw } from "lucide-react";
import { useState } from "react";
import { Button } from "@/components/ui/button";
import { Input } from "@/components/ui/input";
import { Label } from "@/components/ui/label";
import { useRotateStart } from "@/lib/queries";
import { m } from "@/paraglide/messages";

/** The way into the key replacement: what will happen, a passphrase, go. */
export function RotateStart({ id }: { id: string }) {
  const [open, setOpen] = useState(false);
  const [passphrase, setPassphrase] = useState("");
  const start = useRotateStart();
  if (!open) {
    return (
      <Button variant="outline" size="sm" className="self-start" onClick={() => setOpen(true)}>
        <RefreshCw aria-hidden />
        {m.rotate_open()}
      </Button>
    );
  }
  return (
    <form
      aria-label={m.rotate_open()}
      className="flex w-full flex-col gap-3 rounded-[10px] border border-border p-4"
      onSubmit={(e) => {
        e.preventDefault();
        start.mutate({ id, passphrase: passphrase || null });
      }}
    >
      <p className="m-0 text-[13px] leading-normal text-muted-foreground">{m.rotate_explain()}</p>
      <div className="flex max-w-[360px] flex-col gap-1.5">
        <Label htmlFor="rotate-pass">
          {m.newKey_passphrase()}{" "}
          <span className="font-normal text-muted-foreground">{m.newKey_passphraseOptional()}</span>
        </Label>
        <Input
          id="rotate-pass"
          type="password"
          autoComplete="new-password"
          value={passphrase}
          onChange={(e) => setPassphrase(e.target.value)}
        />
      </div>
      <div className="flex gap-2">
        <Button type="submit" size="sm" disabled={start.isPending}>
          {m.rotate_create()}
        </Button>
        <Button type="button" variant="ghost" size="sm" onClick={() => setOpen(false)}>
          {m.common_cancel()}
        </Button>
      </div>
    </form>
  );
}
