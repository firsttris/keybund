import { FolderOpen, SquareTerminal } from "lucide-react";
import { Button } from "@/components/ui/button";
import { useOpenServer } from "@/lib/queries";
import { m } from "@/paraglide/messages";

/** Connects to a server: `ssh` in the terminal, `sftp://` in the file manager. */
export function OpenServer({ id, name }: { id: string; name: string }) {
  const open = useOpenServer();
  return (
    <>
      <Button
        variant="ghost"
        size="sm"
        disabled={open.isPending}
        title={m.server_terminalHint({ name })}
        onClick={() => open.mutate({ id, host: name, how: "terminal" })}
      >
        <SquareTerminal aria-hidden />
        {m.server_terminal()}
      </Button>
      <Button
        variant="ghost"
        size="sm"
        disabled={open.isPending}
        title={m.server_filesHint({ name })}
        onClick={() => open.mutate({ id, host: name, how: "files" })}
      >
        <FolderOpen aria-hidden />
        {m.server_files()}
      </Button>
    </>
  );
}
