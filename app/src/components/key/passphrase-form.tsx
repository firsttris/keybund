import { LockKeyhole } from "lucide-react";
import { useId, useState } from "react";
import { toast } from "sonner";
import { Button } from "@/components/ui/button";
import { Input } from "@/components/ui/input";
import { ErrorSlot, FieldHint, Label } from "@/components/ui/label";
import { errorMessage } from "@/lib/api";
import { useChangePassphrase } from "@/lib/queries";
import { m } from "@/paraglide/messages";

/** The button and behind it the form: the old passphrase, the new one twice. */
export function PassphraseForm({ id }: { id: string }) {
  const [open, setOpen] = useState(false);
  return open ? (
    <Form id={id} onDone={() => setOpen(false)} />
  ) : (
    <Button variant="outline" size="sm" className="self-start" onClick={() => setOpen(true)}>
      <LockKeyhole aria-hidden />
      {m.passphrase_open()}
    </Button>
  );
}

function Form({ id, onDone }: { id: string; onDone: () => void }) {
  const [old, setOld] = useState("");
  const [next, setNext] = useState("");
  const [repeat, setRepeat] = useState("");
  const [submitted, setSubmitted] = useState(false);
  const change = useChangePassphrase();
  const field = useId();
  // A typo would lock the key for good.
  const mismatch = next !== repeat;
  const removes = !next && !repeat;
  const fields = [
    { key: "old", label: m.passphrase_old(), value: old, set: setOld, hint: m.passphrase_oldHint() },
    { key: "new", label: m.passphrase_new(), value: next, set: setNext, hint: m.passphrase_newHint() },
    { key: "repeat", label: m.passphrase_repeat(), value: repeat, set: setRepeat, hint: null },
  ];
  return (
    <form
      aria-label={m.passphrase_open()}
      className="flex w-full flex-col gap-3 rounded-[10px] border border-border p-4"
      onSubmit={(e) => {
        e.preventDefault();
        setSubmitted(true);
        if (mismatch) return;
        change.mutate(
          { id, old, new: next },
          {
            onSuccess: () => {
              toast.success(removes ? m.passphrase_removed() : m.passphrase_changed());
              onDone();
            },
          },
        );
      }}
    >
      <div className="grid grid-cols-[repeat(auto-fit,minmax(200px,1fr))] gap-3">
        {fields.map((f) => (
          <div key={f.key} className="flex flex-col gap-1.5">
            <Label htmlFor={`${field}-${f.key}`}>{f.label}</Label>
            <Input
              id={`${field}-${f.key}`}
              type="password"
              autoComplete={f.key === "old" ? "current-password" : "new-password"}
              value={f.value}
              onChange={(e) => f.set(e.target.value)}
              autoFocus={f.key === "old"}
            />
            {f.hint && <FieldHint>{f.hint}</FieldHint>}
          </div>
        ))}
      </div>
      <ErrorSlot
        message={(submitted && mismatch && m.passphrase_mismatch()) || (change.isError && errorMessage(change.error))}
      />
      <div className="flex justify-end gap-2">
        <Button type="button" variant="ghost" size="sm" onClick={onDone}>
          {m.common_cancel()}
        </Button>
        {/* Nothing in any field: there is nothing to change. */}
        <Button type="submit" size="sm" disabled={change.isPending || (removes && !old)}>
          {removes && old ? m.passphrase_remove() : m.passphrase_save()}
        </Button>
      </div>
    </form>
  );
}
