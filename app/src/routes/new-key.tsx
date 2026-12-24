import { useQuery } from "@tanstack/react-query";
import { useNavigate } from "@tanstack/react-router";
import { ArrowRight } from "lucide-react";
import { useState } from "react";
import { Button } from "@/components/ui/button";
import { Card } from "@/components/ui/card";
import { Input } from "@/components/ui/input";
import { ErrorSlot, FieldHint, Label } from "@/components/ui/label";
import { RadioCards } from "@/components/ui/radio-cards";
import { Spinner } from "@/components/ui/spinner";
import { api, errorMessage } from "@/lib/api";
import type { NewProject } from "@/lib/bindings";
import type { Purpose } from "@/lib/categories";
import { useCreateProject, useProfiles, useScanKeys } from "@/lib/queries";
import { cn, PROFILE_COLORS, slugify } from "@/lib/utils";
import { m } from "@/paraglide/messages";

const mono = "font-mono text-[13px]";

/** A free color, so keys are easy to tell apart. */
function nextColor(used: (string | null)[]): string {
  const colors = Object.keys(PROFILE_COLORS).filter((c) => c !== "zinc");
  return colors.find((c) => !used.includes(c)) ?? colors[used.length % colors.length];
}

/**
 * Creating a key takes one short form: a name, where the key comes from and what it is for.
 * The details of the purpose (which folder, which server) are asked on the key's page.
 */
export function NewKeyPage({ existingKey }: { existingKey?: string }) {
  const navigate = useNavigate();
  const profiles = useProfiles();
  const scan = useScanKeys();
  const create = useCreateProject();
  const [name, setName] = useState("");
  const [mode, setMode] = useState<"generate" | "existing">(existingKey ? "existing" : "generate");
  const [existingPath, setExistingPath] = useState(existingKey ?? "");
  const [passphrase, setPassphrase] = useState("");
  const [comment, setComment] = useState<string | null>(null);
  const [purpose, setPurpose] = useState<Purpose | "later">("later");
  const [submitted, setSubmitted] = useState(false);

  const trimmed = name.trim();
  const id = slugify(trimmed);
  const defaults = useQuery({
    queryKey: ["defaults", trimmed],
    queryFn: () => api.profileDefaults(trimmed),
    enabled: trimmed.length > 0,
  });
  const fresh = defaults.data?.id === id ? defaults.data : null;
  const unused = scan.data?.filter((k) => !k.used_by) ?? [];
  const keyPath = mode === "existing" ? existingPath : (fresh?.key_path ?? `~/.ssh/${id}_ed25519`);

  const error = !trimmed
    ? m.newKey_errorName()
    : !id
      ? m.newKey_errorNameChars()
      : fresh?.id_taken
        ? m.newKey_errorTaken({ name: trimmed })
        : mode === "existing" && !existingPath
          ? m.newKey_errorPick()
          : mode === "generate" && fresh?.key_exists
            ? m.newKey_errorFileExists({ path: keyPath })
            : null;

  const submit = () => {
    setSubmitted(true);
    if (error) return;
    const project: NewProject = {
      profile: {
        id,
        name: trimmed,
        color: nextColor((profiles.data?.profiles ?? []).map((p) => p.profile.color)),
        key: { path: keyPath, comment: null },
        git: null,
        folders: [],
        archived: false,
        next_key: null,
        hosts: [],
      },
      key:
        mode === "existing"
          ? { type: "existing", path: existingPath }
          : { type: "generate", comment: (comment ?? fresh?.key_comment ?? id).trim(), passphrase: passphrase || null },
      make_default: false,
    };
    create.mutate(
      { project, openPage: false },
      {
        onSuccess: (created) =>
          navigate({
            to: "/profile/$id",
            params: { id: created.profile.profile.id },
            // The key's page goes on with the form for the purpose.
            search: purpose === "later" ? {} : { add: purpose },
          }),
      },
    );
  };

  return (
    <>
      <div className="flex max-w-[640px] flex-col gap-1.5">
        <h1 className="m-0 text-[26px] font-semibold tracking-tight">{m.newKey_title()}</h1>
        <p className="m-0 leading-normal text-muted-foreground">{m.newKey_intro()}</p>
      </div>
      <Card className="max-w-[640px]">
        <form
          aria-label={m.sidebar_newKey()}
          className="flex flex-col gap-5"
          onSubmit={(e) => {
            e.preventDefault();
            submit();
          }}
        >
          <div className="flex flex-col gap-1.5">
            <Label htmlFor="key-name">{m.newKey_name()}</Label>
            <Input
              id="key-name"
              autoFocus
              placeholder={m.newKey_namePlaceholder()}
              value={name}
              onChange={(e) => setName(e.target.value)}
            />
          </div>

          <RadioCards
            label={m.newKey_key()}
            value={mode}
            onChange={setMode}
            options={[
              {
                value: "generate",
                title: m.newKey_generate(),
                text: id ? `ed25519 · ${keyPath}` : m.newKey_generateHint(),
                mono: !!id,
              },
              { value: "existing", title: m.newKey_existing(), text: m.newKey_existingHint() },
            ]}
          />

          {mode === "generate" ? (
            <div className="flex flex-col gap-3">
              <div className="flex flex-col gap-1.5">
                <Label htmlFor="key-pass">
                  {m.newKey_passphrase()}{" "}
                  <span className="font-normal text-muted-foreground">{m.newKey_passphraseOptional()}</span>
                </Label>
                <Input
                  id="key-pass"
                  type="password"
                  autoComplete="new-password"
                  value={passphrase}
                  onChange={(e) => setPassphrase(e.target.value)}
                />
                <FieldHint>{m.newKey_passphraseHint()}</FieldHint>
              </div>
              <details>
                <summary className="cursor-pointer text-[13px] text-muted-foreground hover:text-foreground">
                  {m.newKey_moreOptions()}
                </summary>
                <div className="mt-3 flex flex-col gap-1.5">
                  <Label htmlFor="key-comment">{m.newKey_comment()}</Label>
                  <Input
                    id="key-comment"
                    className={mono}
                    value={comment ?? fresh?.key_comment ?? ""}
                    onChange={(e) => setComment(e.target.value)}
                  />
                  <FieldHint>{m.newKey_commentHint()}</FieldHint>
                </div>
              </details>
            </div>
          ) : (
            <fieldset className="m-0 flex flex-col gap-2 border-0 p-0">
              <legend className="mb-2 text-[13px] font-medium">{m.newKey_fromSsh()}</legend>
              {scan.isPending && <Spinner />}
              {scan.isSuccess && unused.length === 0 && <FieldHint>{m.newKey_noUnused()}</FieldHint>}
              {unused.map((k) => (
                <label
                  key={k.key.path}
                  className={cn(
                    "flex items-center gap-3 rounded-lg border p-3",
                    existingPath === k.key.path ? "border-foreground" : "border-border",
                  )}
                >
                  <input
                    type="radio"
                    name="existing-key"
                    checked={existingPath === k.key.path}
                    onChange={() => setExistingPath(k.key.path)}
                  />
                  <span className="flex min-w-0 flex-col gap-0.5">
                    <span className={mono}>{k.key.path}</span>
                    <span className="truncate font-mono text-xs text-muted-foreground">
                      {k.key.fingerprint}
                      {k.key.comment && ` · ${k.key.comment}`}
                    </span>
                  </span>
                </label>
              ))}
            </fieldset>
          )}

          <div className="flex flex-col gap-2">
            <span aria-hidden className="text-[13px] font-medium">
              {m.newKey_purpose()}
            </span>
            <RadioCards
              label={m.newKey_purpose()}
              value={purpose}
              onChange={setPurpose}
              options={[
                { value: "folder", title: m.usage_folder(), text: m.usage_folderTile() },
                { value: "git", title: m.usage_account(), text: m.usage_accountTile() },
                { value: "server", title: m.usage_server(), text: m.usage_serverTile() },
                { value: "later", title: m.newKey_later(), text: m.newKey_laterHint() },
              ]}
            />
          </div>

          <ErrorSlot message={(submitted && error) || (create.isError && errorMessage(create.error))} />
          <Button type="submit" size="lg" className="self-end" disabled={create.isPending}>
            {create.isPending && <Spinner className="size-3.5" />}
            {m.newKey_create()}
            <ArrowRight aria-hidden />
          </Button>
        </form>
      </Card>
    </>
  );
}
