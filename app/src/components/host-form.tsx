import { useId, useState } from "react";
import { Button } from "@/components/ui/button";
import { Input } from "@/components/ui/input";
import { FieldHint, Label } from "@/components/ui/label";
import { Select } from "@/components/ui/select";
import { Spinner } from "@/components/ui/spinner";
import type { HostEntry, Provider } from "@/lib/bindings";
import { useServerNames } from "@/lib/queries";
import { defaultHostname, GIT_PROVIDERS, providerLabel } from "@/lib/utils";
import { m } from "@/paraglide/messages";

const mono = "font-mono text-[13px]";

/** Adds a Git account or a server, or changes one (`initial`). */
export function HostForm({
  kind,
  initial,
  saving = false,
  onSave,
  onCancel,
}: {
  kind: "git" | "server";
  /** The host to change; without it the form adds one. */
  initial?: HostEntry;
  /** A save is running: the form closes on success, until then a second submit would add the host twice. */
  saving?: boolean;
  onSave: (h: HostEntry) => void;
  onCancel: () => void;
}) {
  const server = kind === "server";
  const [provider, setProvider] = useState<Provider>(initial?.provider ?? (server ? "generic" : "github"));
  const [hostname, setHostname] = useState(initial?.hostname ?? (server ? "" : defaultHostname("github")));
  const [alias, setAlias] = useState(initial?.alias ?? "");
  const [user, setUser] = useState(initial?.user ?? "");
  const [port, setPort] = useState(initial?.port ? String(initial.port) : "");
  const [jump, setJump] = useState(initial?.proxy_jump ?? "");
  const others = useServerNames().filter((n) => n !== initial?.alias && n !== initial?.hostname);
  const id = useId();
  const label = initial
    ? m.hostForm_edit({ name: initial.alias ?? initial.hostname })
    : server
      ? m.hostForm_server()
      : m.hostForm_account();
  return (
    <form
      aria-label={label}
      className="flex flex-col gap-3 rounded-lg border border-border p-3"
      onSubmit={(e) => {
        e.preventDefault();
        if (saving || !hostname.trim()) return;
        onSave({
          provider,
          hostname: hostname.trim(),
          alias: alias.trim() || null,
          // Accounts have no field for it; one from profiles.toml is kept.
          user: user.trim() || null,
          port: port ? Number(port) : null,
          proxy_jump: jump.trim() || null,
        });
      }}
    >
      <div className="grid grid-cols-2 gap-3">
        {!server && (
          <div className="flex flex-col gap-1.5">
            <Label htmlFor={`${id}-provider`}>{m.hostForm_provider()}</Label>
            <Select
              id={`${id}-provider`}
              value={provider}
              onChange={(e) => {
                const p = e.target.value as Provider;
                setProvider(p);
                setHostname(defaultHostname(p));
              }}
            >
              {GIT_PROVIDERS.map((p) => (
                <option key={p} value={p}>
                  {providerLabel(p)}
                </option>
              ))}
            </Select>
          </div>
        )}
        <div className="flex flex-col gap-1.5">
          <Label htmlFor={`${id}-name`}>{server ? m.hostForm_hostOrIp() : m.hostForm_hostname()}</Label>
          <Input
            id={`${id}-name`}
            className={mono}
            value={hostname}
            placeholder={server ? "192.168.1.5" : undefined}
            onChange={(e) => setHostname(e.target.value)}
            required
            autoFocus={!!initial}
          />
        </div>
        <div className="flex flex-col gap-1.5">
          <Label htmlFor={`${id}-alias`}>
            {m.hostForm_alias()} <span className="font-normal text-muted-foreground">{m.hostForm_optional()}</span>
          </Label>
          <Input
            id={`${id}-alias`}
            className={mono}
            value={alias}
            onChange={(e) => setAlias(e.target.value)}
            placeholder={server ? "nas" : m.hostForm_aliasPlaceholder()}
          />
        </div>
        {server && (
          <div className="flex flex-col gap-1.5">
            <Label htmlFor={`${id}-user`}>{m.hostForm_user()}</Label>
            <Input id={`${id}-user`} className={mono} value={user} onChange={(e) => setUser(e.target.value)} />
          </div>
        )}
        <div className="flex flex-col gap-1.5">
          <Label htmlFor={`${id}-port`}>{m.hostForm_port()}</Label>
          <Input
            id={`${id}-port`}
            inputMode="numeric"
            pattern="[0-9]*"
            className={mono}
            value={port}
            onChange={(e) => setPort(e.target.value)}
            placeholder="22"
          />
        </div>
        {server && (
          <div className="col-span-2 flex flex-col gap-1.5">
            <Label htmlFor={`${id}-jump`}>
              {m.hostForm_jump()} <span className="font-normal text-muted-foreground">{m.hostForm_optional()}</span>
            </Label>
            <Input
              id={`${id}-jump`}
              className={mono}
              value={jump}
              onChange={(e) => setJump(e.target.value)}
              placeholder="bastion"
              list={`${id}-servers`}
            />
            <datalist id={`${id}-servers`}>
              {others.map((n) => (
                <option key={n} value={n} />
              ))}
            </datalist>
            <FieldHint>{m.hostForm_jumpHint()}</FieldHint>
          </div>
        )}
      </div>
      <FieldHint>{server ? m.hostForm_serverAliasHint() : m.hostForm_accountAliasHint()}</FieldHint>
      <div className="flex justify-end gap-2">
        <Button type="button" variant="ghost" size="sm" onClick={onCancel}>
          {m.common_cancel()}
        </Button>
        <Button size="sm" type="submit" disabled={saving}>
          {saving && <Spinner className="size-3" />}
          {server ? m.hostForm_saveServer() : m.hostForm_saveAccount()}
        </Button>
      </div>
    </form>
  );
}
