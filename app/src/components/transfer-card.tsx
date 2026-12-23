import { Link } from "@tanstack/react-router";
import { FileDown, FileUp } from "lucide-react";
import { Button, buttonVariants } from "@/components/ui/button";
import { Card, CardTitle } from "@/components/ui/card";
import { FieldHint } from "@/components/ui/label";
import { useExportSettings, useProfiles } from "@/lib/queries";
import { pickExportTarget } from "@/lib/tauri";
import { cn } from "@/lib/utils";
import { m } from "@/paraglide/messages";

/** Settings: take all entries to another computer, or bring them from there. */
export function TransferCard() {
  const run = useExportSettings();
  const empty = !useProfiles().data?.profiles.length;
  const save = async () => {
    const path = await pickExportTarget();
    if (path) run.mutate(path);
  };
  return (
    <Card className="col-span-full" aria-labelledby="transfer-title">
      <CardTitle id="transfer-title">{m.transfer_title()}</CardTitle>
      <FieldHint>{m.transfer_intro()}</FieldHint>
      <div className="flex flex-wrap gap-2">
        <Button variant="outline" disabled={empty || run.isPending} onClick={save}>
          <FileDown aria-hidden />
          {m.transfer_export()}
        </Button>
        <Link to="/transfer" className={cn(buttonVariants({ variant: "outline" }), "no-underline")}>
          <FileUp aria-hidden />
          {m.transfer_import()}
        </Link>
      </div>
    </Card>
  );
}
