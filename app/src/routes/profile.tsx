import { Link } from "@tanstack/react-router";
import { Check, Copy } from "lucide-react";
import { useState } from "react";
import { ColorDot } from "@/components/color-dot";
import { ArchivedCard } from "@/components/key/archived-card";
import { DangerCard } from "@/components/key/danger-card";
import { GeneratedConfig } from "@/components/key/generated-config";
import { GitCard, GlobalIdentityCard } from "@/components/key/git-card";
import { KeyCard } from "@/components/key/key-card";
import { RotationCard } from "@/components/key/rotation-card";
import { UsageCard } from "@/components/key/usage-card";
import { EditButton } from "@/components/key/usage-row";
import { KeyNameForm } from "@/components/key-name-form";
import { ConfigStatus } from "@/components/pending-banner";
import { Badge } from "@/components/ui/badge";
import { Button } from "@/components/ui/button";
import { Spinner } from "@/components/ui/spinner";
import { Tabs, TabsContent, TabsList, TabsTrigger } from "@/components/ui/tabs";
import { errorMessage } from "@/lib/api";
import type { ProfileView } from "@/lib/bindings";
import { gitAccounts, type Purpose } from "@/lib/categories";
import { useCopyPublicKey, useProfile } from "@/lib/queries";
import { formatAge } from "@/lib/utils";
import { m } from "@/paraglide/messages";

export function ProfilePage({ id, add }: { id: string; add?: Purpose }) {
  const { data: view, isPending, error } = useProfile(id);
  if (isPending) return <Spinner />;
  if (error) return <p role="alert">{errorMessage(error)}</p>;
  if (!view) {
    return (
      <div className="flex flex-col gap-3">
        <h1 className="m-0 text-xl font-semibold">{m.key_notFound()}</h1>
        <Link to="/">{m.key_toOverview()}</Link>
      </div>
    );
  }
  return <KeyDetail key={view.profile.id} view={view} add={add} />;
}

function KeyDetail({ view, add }: { view: ProfileView; add?: Purpose }) {
  const { profile, key } = view;
  const copy = useCopyPublicKey();
  const [copied, setCopied] = useState(false);
  const [renaming, setRenaming] = useState(false);
  const usesGit = profile.folders.length > 0 || view.is_default || gitAccounts(profile).length > 0;

  const onCopy = () =>
    copy.mutate(
      { id: profile.id },
      {
        onSuccess: () => {
          setCopied(true);
          setTimeout(() => setCopied(false), 1600);
        },
      },
    );

  return (
    <>
      <div className="flex items-center gap-2 text-[13px] text-muted-foreground">
        <Link to="/" className="text-muted-foreground no-underline hover:text-foreground">
          {m.sidebar_keys()}
        </Link>
        <span aria-hidden>/</span>
        <span className="text-foreground">{profile.name}</span>
      </div>

      <header className="flex flex-wrap items-start justify-between gap-4">
        <div className="flex min-w-0 flex-col gap-1.5">
          {renaming ? (
            <KeyNameForm profile={profile} onDone={() => setRenaming(false)} />
          ) : (
            <div className="flex flex-wrap items-center gap-3">
              <ColorDot color={profile.color} className="size-3" />
              <h1 className="m-0 text-[26px] font-semibold tracking-tight">{profile.name}</h1>
              {!profile.archived && <EditButton label={m.keyName_form()} onClick={() => setRenaming(true)} />}
              {view.is_default && <Badge variant="outline">{m.usage_default()}</Badge>}
              {profile.archived && <Badge variant="muted">{m.key_archived()}</Badge>}
            </div>
          )}
          <p className="m-0 text-muted-foreground">
            <span className="font-mono text-[13px] text-secondary-foreground">{key.path}</span>
            {key.created && ` · ${m.key_created({ when: formatAge(key.age_days) })}`}
          </p>
        </div>
        {!profile.archived && (
          <Button onClick={onCopy} className="min-w-[156px]" disabled={!key.public_key}>
            {copied ? <Check aria-hidden strokeWidth={2.4} /> : <Copy aria-hidden />}
            {copied ? m.key_copied() : m.key_copyPubkey()}
          </Button>
        )}
      </header>

      <Tabs defaultValue="overview" className="flex flex-col gap-6">
        <TabsList aria-label={m.key_view()}>
          <TabsTrigger value="overview">{m.home_title()}</TabsTrigger>
          <TabsTrigger value="config">{m.key_generatedConfig()}</TabsTrigger>
        </TabsList>
        <TabsContent value="overview">
          <div className="grid grid-cols-[repeat(auto-fit,minmax(320px,1fr))] gap-4 max-[640px]:grid-cols-1">
            <RotationCard view={view} />
            <UsageCard view={view} add={add} />
            <KeyCard view={view} onCopy={onCopy} />
            {/* A stored identity stays visible (and clearable) even without folders. */}
            {profile.folders.length > 0 || profile.git ? (
              <GitCard key={JSON.stringify(profile.git)} profile={profile} />
            ) : (
              usesGit && <GlobalIdentityCard />
            )}
            {profile.archived ? <ArchivedCard view={view} /> : <DangerCard view={view} />}
          </div>
        </TabsContent>
        <TabsContent value="config">
          <GeneratedConfig id={profile.id} archived={profile.archived} />
        </TabsContent>
      </Tabs>

      <ConfigStatus />
    </>
  );
}
