import { useNavigate } from "@tanstack/react-router";
import { ArchiveRestore, Trash2 } from "lucide-react";
import { toast } from "sonner";
import { Button } from "@/components/ui/button";
import { Card, CardDescription, CardTitle } from "@/components/ui/card";
import {
  AlertDialog,
  AlertDialogAction,
  AlertDialogCancel,
  AlertDialogContent,
  AlertDialogDescription,
  AlertDialogFooter,
  AlertDialogTitle,
  AlertDialogTrigger,
} from "@/components/ui/dialog";
import type { ProfileView } from "@/lib/bindings";
import { useDeleteProfile, useRestoreProfile } from "@/lib/queries";
import { m } from "@/paraglide/messages";

/** The way out of the archive: back into use, or gone for good. */
export function ArchivedCard({ view }: { view: ProfileView }) {
  const { id, name } = view.profile;
  const restore = useRestoreProfile();
  const remove = useDeleteProfile();
  const navigate = useNavigate();
  return (
    <Card aria-labelledby="archived-title">
      <CardTitle id="archived-title">{m.archived_title()}</CardTitle>
      <CardDescription>{m.archived_intro()}</CardDescription>
      <div className="flex flex-wrap gap-2">
        <Button
          variant="outline"
          disabled={restore.isPending || !view.key.private_exists}
          onClick={() => restore.mutate(id, { onSuccess: () => toast.success(m.archived_restored({ name })) })}
        >
          <ArchiveRestore aria-hidden />
          {m.archived_restore()}
        </Button>
        <AlertDialog>
          <AlertDialogTrigger asChild>
            <Button variant="destructive">
              <Trash2 aria-hidden />
              {m.archived_delete()}
            </Button>
          </AlertDialogTrigger>
          <AlertDialogContent>
            <AlertDialogTitle>{m.archived_confirmTitle({ name })}</AlertDialogTitle>
            <AlertDialogDescription>{m.archived_confirmText()}</AlertDialogDescription>
            <AlertDialogFooter>
              <AlertDialogCancel>{m.common_cancel()}</AlertDialogCancel>
              <AlertDialogAction
                onClick={() =>
                  remove.mutate(id, {
                    onSuccess: () => {
                      toast.success(m.archived_deleted({ name }));
                      navigate({ to: "/" });
                    },
                  })
                }
              >
                {m.archived_delete()}
              </AlertDialogAction>
            </AlertDialogFooter>
          </AlertDialogContent>
        </AlertDialog>
      </div>
    </Card>
  );
}
