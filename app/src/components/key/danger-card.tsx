import { useNavigate } from "@tanstack/react-router";
import { Archive } from "lucide-react";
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
import { useArchiveProfile } from "@/lib/queries";
import { m } from "@/paraglide/messages";

export function DangerCard({ view }: { view: ProfileView }) {
  const archive = useArchiveProfile();
  const navigate = useNavigate();
  const { profile } = view;
  return (
    <Card aria-labelledby="manage-title">
      <CardTitle id="manage-title">{m.manage_title()}</CardTitle>
      <CardDescription>{m.manage_intro()}</CardDescription>
      <div className="flex flex-wrap gap-2">
        <AlertDialog>
          <AlertDialogTrigger asChild>
            <Button variant="destructive">
              <Archive aria-hidden />
              {m.manage_archive()}
            </Button>
          </AlertDialogTrigger>
          <AlertDialogContent>
            <AlertDialogTitle>{m.manage_confirmTitle({ name: profile.name })}</AlertDialogTitle>
            <AlertDialogDescription>{m.manage_confirmText()}</AlertDialogDescription>
            <AlertDialogFooter>
              <AlertDialogCancel>{m.common_cancel()}</AlertDialogCancel>
              <AlertDialogAction
                onClick={() =>
                  archive.mutate(profile.id, {
                    onSuccess: (res) => {
                      toast.success(m.manage_archived({ name: profile.name }), {
                        description: res.remove_key_urls.length
                          ? m.manage_removeAtProvider({ url: res.remove_key_urls[0] })
                          : undefined,
                      });
                      navigate({ to: "/" });
                    },
                  })
                }
              >
                {m.manage_archive()}
              </AlertDialogAction>
            </AlertDialogFooter>
          </AlertDialogContent>
        </AlertDialog>
      </div>
    </Card>
  );
}
