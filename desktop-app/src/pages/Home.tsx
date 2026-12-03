import { GitBranch, ShieldCheck } from "lucide-react";
import { Badge } from "@/components/primitives/Badge";
import { Card, CardBody, CardHeader } from "@/components/primitives/Card";
import type { SystemInfo } from "@/lib/bindings/SystemInfo";

interface HomeProps {
  info: SystemInfo | null;
}

/** Landing page for the foundation milestone. */
export function Home({ info }: HomeProps) {
  return (
    <div className="mx-auto flex max-w-3xl flex-col gap-6 px-8 py-12">
      <div className="flex items-start gap-4">
        <div className="grid size-12 shrink-0 place-items-center rounded-card bg-raised text-accent">
          <ShieldCheck className="size-6" aria-hidden="true" />
        </div>
        <div className="min-w-0 space-y-1">
          <h1 className="text-xl font-semibold tracking-tight">GitSafe Desktop</h1>
          <p className="max-w-xl text-sm leading-6 text-ink-soft">
            Back up your GitHub repositories as restorable git bundles, entirely on this
            machine.
          </p>
        </div>
        <Badge tone="info" className="ml-auto shrink-0">
          M0 scaffold
        </Badge>
      </div>

      <Card>
        <CardHeader>
          <GitBranch className="size-4 text-ink-muted" aria-hidden="true" />
          <span className="text-xs font-medium text-ink-soft">Foundation</span>
        </CardHeader>
        <CardBody className="space-y-2 text-xs leading-5 text-ink-soft">
          <p>
            The Rust core, typed IPC bridge, redacted logging and design tokens are wired.
          </p>
          <p>Sign-in and backups arrive in the next milestones.</p>
        </CardBody>
      </Card>

      <Card>
        <CardHeader>
          <span className="text-xs font-medium text-ink-soft">Build</span>
        </CardHeader>
        <CardBody className="grid grid-cols-3 gap-2">
          <Field label="Version" value={info?.app_version ?? "…"} />
          <Field label="Platform" value={info?.os ?? "…"} />
          <Field label="Arch" value={info?.arch ?? "…"} />
        </CardBody>
      </Card>
    </div>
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
