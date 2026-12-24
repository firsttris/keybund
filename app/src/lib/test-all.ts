import { useMutation, useQueryClient } from "@tanstack/react-query";
import { useState } from "react";
import { toast } from "sonner";
import { m } from "@/paraglide/messages";
import { api } from "./api";
import type { ProfileView } from "./bindings";
import { ensureHostKey } from "./host-keys";
import { keys } from "./queries";

/**
 * Tests every host of the given keys, one after the other: a passphrase or an unknown host key asks
 * the user, and several questions at once would be a mess.
 */
export function useTestAll(views: ProfileView[]) {
  const client = useQueryClient();
  const targets = views.flatMap(({ profile }) =>
    profile.hosts.map((h) => ({ id: profile.id, host: h.alias ?? h.hostname })),
  );
  const [done, setDone] = useState(0);
  const run = useMutation({
    mutationFn: async () => {
      setDone(0);
      let failed = 0;
      for (const { id, host } of targets) {
        // A declined host key or a missing ssh fails this host; the others still get their turn.
        const ok = await ensureHostKey(id, host)
          .then(() => api.testConnection(id, host, false))
          .then(
            (r) => r.success,
            () => false,
          );
        if (!ok) failed++;
        setDone((n) => n + 1);
        await client.invalidateQueries({ queryKey: keys.profiles });
      }
      return failed;
    },
    onSuccess: (failed) =>
      failed === 0 ? toast.success(m.testAll_fine()) : toast.error(m.testAll_failed({ failed, total: targets.length })),
  });
  return { start: () => run.mutate(), running: run.isPending, done, total: targets.length };
}
