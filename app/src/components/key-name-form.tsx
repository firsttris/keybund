import { useId, useState } from "react";
import { ColorDot } from "@/components/color-dot";
import { Button } from "@/components/ui/button";
import { Input } from "@/components/ui/input";
import { FieldError, Label } from "@/components/ui/label";
import { errorMessage } from "@/lib/api";
import type { Profile } from "@/lib/bindings";
import { useUpdateProfile } from "@/lib/queries";
import { cn, colorName, PROFILE_COLORS } from "@/lib/utils";
import { m } from "@/paraglide/messages";

/** Changes a key's display name and colour; its id and file stay as they are. */
export function KeyNameForm({ profile, onDone }: { profile: Profile; onDone: () => void }) {
  const update = useUpdateProfile(profile.id);
  const [name, setName] = useState(profile.name);
  const [color, setColor] = useState(profile.color ?? "zinc");
  const id = useId();
  return (
    <form
      aria-label={m.keyName_form()}
      className="flex flex-col gap-3"
      onSubmit={(e) => {
        e.preventDefault();
        if (name.trim()) update.mutate((p) => ({ ...p, name: name.trim(), color }), { onSuccess: onDone });
      }}
    >
      <div className="flex flex-wrap items-end gap-3">
        <div className="flex min-w-[220px] flex-1 flex-col gap-1.5">
          <Label htmlFor={`${id}-name`}>{m.newKey_name()}</Label>
          <Input id={`${id}-name`} value={name} onChange={(e) => setName(e.target.value)} required autoFocus />
        </div>
        <fieldset className="m-0 flex h-[38px] items-center gap-1 border-0 p-0" aria-label={m.keyName_color()}>
          {Object.keys(PROFILE_COLORS).map((c) => (
            <label
              key={c}
              title={colorName(c)}
              className={cn(
                "flex size-7 cursor-pointer items-center justify-center rounded-md border border-transparent hover:bg-muted has-focus-visible:border-ring",
                c === color && "border-border bg-muted",
              )}
            >
              <input
                type="radio"
                name={`${id}-color`}
                className="sr-only"
                aria-label={colorName(c)}
                checked={c === color}
                onChange={() => setColor(c)}
              />
              <ColorDot color={c} className="size-3" />
            </label>
          ))}
        </fieldset>
      </div>
      <div className="flex gap-2">
        <Button size="sm" type="submit" disabled={update.isPending || !name.trim()}>
          {m.keyName_save()}
        </Button>
        <Button variant="ghost" size="sm" onClick={onDone}>
          {m.common_cancel()}
        </Button>
      </div>
      {update.isError && <FieldError>{errorMessage(update.error)}</FieldError>}
    </form>
  );
}
