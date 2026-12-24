import { useState } from "react";
import { Button } from "@/components/ui/button";
import { Card, CardDescription, CardTitle } from "@/components/ui/card";
import { Input } from "@/components/ui/input";
import { ErrorSlot, FieldHint, Label } from "@/components/ui/label";
import { Switch } from "@/components/ui/switch";
import type { Profile } from "@/lib/bindings";
import { useProfiles, useUpdateProfile } from "@/lib/queries";
import { isValidEmail } from "@/lib/utils";
import { m } from "@/paraglide/messages";

/** Git uses the identity of ~/.gitconfig wherever a key sets none. */
function useGlobalIdentity() {
  return useProfiles().data?.global_identity ?? { name: null, email: null };
}

function formatIdentity(id: { name: string | null; email: string | null }): string | null {
  if (!id.name && !id.email) return null;
  return [id.name, id.email && `<${id.email}>`].filter(Boolean).join(" ");
}

/** A key without git folders has no identity of its own. */
export function GlobalIdentityCard() {
  const global = formatIdentity(useGlobalIdentity());
  return (
    <Card aria-labelledby="git-title">
      <CardTitle id="git-title">{m.which_identity()}</CardTitle>
      <CardDescription>{global ? m.identity_globalApplies() : m.identity_globalMissing()}</CardDescription>
      {global && <span className="font-mono text-[13px]">{global}</span>}
      <FieldHint>{m.identity_ownViaFolder()}</FieldHint>
    </Card>
  );
}

/** Remounted (via `key`) whenever the saved identity changes, so the fields never show stale values. */
export function GitCard({ profile }: { profile: Profile }) {
  const update = useUpdateProfile(profile.id);
  const global = useGlobalIdentity();
  const git = profile.git ?? { name: "", email: "", sign: false };
  const [name, setName] = useState(git.name);
  const [email, setEmail] = useState(git.email);
  const dirty = name !== git.name || email !== git.email;
  const emailOk = email === "" || isValidEmail(email);
  // Nothing of its own: the key simply follows ~/.gitconfig.
  const orNull = (g: { name: string; email: string; sign: boolean }) => (g.name || g.email || g.sign ? g : null);
  const save = () =>
    update.mutate((p) => ({
      ...p,
      git: orNull({ name: name.trim(), email: email.trim(), sign: p.git?.sign ?? false }),
    }));
  // The switch changes only signing, never half-typed name or e-mail.
  const setSign = (sign: boolean) =>
    update.mutate((p) => ({ ...p, git: orNull({ ...(p.git ?? { name: "", email: "" }), sign }) }));
  return (
    <Card aria-labelledby="git-title">
      <CardTitle id="git-title">{m.which_identity()}</CardTitle>
      <CardDescription>{m.identity_intro()}</CardDescription>
      <form
        className="flex flex-col gap-3"
        onSubmit={(e) => {
          e.preventDefault();
          if (emailOk) save();
        }}
      >
        <div className="grid grid-cols-2 gap-3">
          <div className="flex flex-col gap-1.5">
            <Label htmlFor="git-name" className="text-xs font-normal text-muted-foreground">
              {m.newKey_name()}
            </Label>
            <Input
              id="git-name"
              value={name}
              placeholder={global.name ?? ""}
              onChange={(e) => setName(e.target.value)}
              disabled={profile.archived}
            />
          </div>
          <div className="flex flex-col gap-1.5">
            <Label htmlFor="git-mail" className="text-xs font-normal text-muted-foreground">
              {m.identity_email()}
            </Label>
            <Input
              id="git-mail"
              type="email"
              value={email}
              placeholder={global.email ?? ""}
              aria-invalid={!emailOk}
              onChange={(e) => setEmail(e.target.value)}
              disabled={profile.archived}
            />
          </div>
        </div>
        <div className="flex items-start justify-between gap-3">
          <ErrorSlot message={!emailOk && m.identity_invalidEmail()} />
          <Button size="sm" type="submit" disabled={!dirty || !emailOk || update.isPending || profile.archived}>
            {m.identity_save()}
          </Button>
        </div>
      </form>
      <div className="flex items-center justify-between gap-3">
        <div className="flex flex-col gap-0.5">
          <span id="sign-label" className="text-[13px] font-medium">
            {m.identity_sign()}
          </span>
          <span className="text-xs text-muted-foreground">
            {m.identity_signHint()}
            {!git.email && ` ${m.identity_signNeedsEmail()}`}
          </span>
        </div>
        <Switch
          aria-labelledby="sign-label"
          checked={git.sign}
          disabled={profile.archived || update.isPending || (!git.email && !git.sign)}
          onCheckedChange={setSign}
        />
      </div>
    </Card>
  );
}
