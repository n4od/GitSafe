import { GitBranch, ShieldCheck, Sparkles } from "lucide-react";
import { AuthPanel } from "@/components/auth/AuthPanel";
import { Badge } from "@/components/primitives/Badge";
import { Card, CardBody, CardHeader } from "@/components/primitives/Card";
import { RepositoryList } from "@/components/repos/RepositoryList";
import type { AuthSession } from "@/lib/bindings/AuthSession";
import type { SystemInfo } from "@/lib/bindings/SystemInfo";
import { useSession } from "@/stores/auth";

interface HomeProps {
  info: SystemInfo | null;
}

/** Landing route: sign-in while signed out, the account overview once signed in. */
export function Home({ info }: HomeProps) {
  const session = useSession();

  if (!session) {
    return (
      <div className="grid min-h-full place-items-center px-6 py-10">
        <div className="flex w-full max-w-md flex-col items-center gap-5">
          <div className="flex items-center gap-3">
            <div className="grid size-12 place-items-center rounded-card bg-raised text-accent">
              <ShieldCheck className="size-6" aria-hidden="true" />
            </div>
            <div>
              <h1 className="text-xl font-semibold tracking-tight">GitSafe Desktop</h1>
              <p className="text-xs text-ink-soft">
                Back up your GitHub repositories, locally.
              </p>
            </div>
          </div>
          <AuthPanel />
        </div>
      </div>
    );
  }

  return <SignedIn session={session} info={info} />;
}

function SignedIn({ session, info }: { session: AuthSession; info: SystemInfo | null }) {
  return (
    <div className="mx-auto flex max-w-3xl flex-col gap-6 px-8 py-12">
      <div className="flex items-start gap-4">
        {session.avatarUrl ? (
          <img
            src={session.avatarUrl}
            alt=""
            className="size-12 rounded-full bg-overlay"
          />
        ) : null}
        <div className="min-w-0 space-y-1">
          <h1 className="text-xl font-semibold tracking-tight">
            {session.displayName || session.login}
          </h1>
          <p className="text-sm text-ink-soft">@{session.login}</p>
        </div>
        <Badge tone="success" className="ml-auto shrink-0">
          Signed in
        </Badge>
      </div>

      <Card>
        <CardHeader>
          <GitBranch className="size-4 text-ink-muted" aria-hidden="true" />
          <span className="text-xs font-medium text-ink-soft">Scopes granted</span>
        </CardHeader>
        <CardBody className="flex flex-wrap gap-2">
          {session.scopes.length > 0 ? (
            session.scopes.map((scope) => (
              <Badge key={scope} tone="neutral">
                {scope}
              </Badge>
            ))
          ) : (
            <span className="text-xs text-ink-soft">No scopes reported</span>
          )}
        </CardBody>
      </Card>

      <RepositoryList />

      <Card>
        <CardHeader>
          <Sparkles className="size-4 text-ink-muted" aria-hidden="true" />
          <span className="text-xs font-medium text-ink-soft">What&apos;s next</span>
        </CardHeader>
        <CardBody className="space-y-2 text-xs leading-5 text-ink-soft">
          <p>Repository listing arrives in M4 and the backup engine in M5.</p>
          <p>Until then, this confirms the full sign-in round trip and token custody.</p>
        </CardBody>
      </Card>

      {info ? <BuildCard info={info} /> : null}
    </div>
  );
}

function BuildCard({ info }: { info: SystemInfo }) {
  return (
    <Card>
      <CardHeader>
        <span className="text-xs font-medium text-ink-soft">Build</span>
      </CardHeader>
      <CardBody className="grid grid-cols-3 gap-2">
        <Field label="Version" value={info.app_version} />
        <Field label="Platform" value={info.os} />
        <Field label="Arch" value={info.arch} />
      </CardBody>
    </Card>
  );
}

function Field({ label, value }: { label: string; value: string }) {
  return (
    <div className="rounded-control bg-overlay px-3 py-2">
      <div className="text-[10px] uppercase tracking-wide text-ink-muted">{label}</div>
      <div className="mt-0.5 font-mono text-xs text-ink">{value}</div>
    </div>
  );
}
