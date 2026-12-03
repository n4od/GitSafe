import type { ReactNode } from "react";
import { RotateCw, Trash2 } from "lucide-react";
import { Badge } from "@/components/primitives/Badge";
import { Button } from "@/components/primitives/Button";
import { Card, CardBody, CardHeader } from "@/components/primitives/Card";
import { ProgressBar } from "@/components/primitives/ProgressBar";
import { Skeleton } from "@/components/primitives/Skeleton";
import { Spinner } from "@/components/primitives/Spinner";
import { Tooltip } from "@/components/primitives/Tooltip";
import { StatusBadge } from "@/components/status/StatusBadge";
import { ALL_BACKUP_STATUSES } from "@/lib/backup-status";
import { toast } from "@/stores/toasts";

/**
 * Dev-only gallery: every primitive in every state. Tree-shaken out of
 * production because nothing imports it outside the dev route.
 */
export function KitchenSink() {
  return (
    <div className="h-full overflow-y-auto">
      <div className="mx-auto flex max-w-4xl flex-col gap-5 px-8 py-8">
        <header>
          <h1 className="text-lg font-semibold tracking-tight text-ink">
            Component gallery
          </h1>
          <p className="mt-1 text-xs text-ink-soft">
            Dev-only: renders every primitive in every state.
          </p>
        </header>

        <Section title="Buttons">
          <Row>
            <Button variant="primary">Primary</Button>
            <Button variant="secondary">Secondary</Button>
            <Button variant="ghost">Ghost</Button>
            <Button variant="danger" leadingIcon={<Trash2 className="size-3.5" />}>
              Danger
            </Button>
          </Row>
          <Row>
            <Button size="sm">Small</Button>
            <Button size="md">Medium</Button>
            <Button loading>Loading</Button>
            <Button disabled>Disabled</Button>
          </Row>
        </Section>

        <Section title="Badges">
          <Row>
            <Badge tone="neutral">Neutral</Badge>
            <Badge tone="info">Info</Badge>
            <Badge tone="success">Success</Badge>
            <Badge tone="warning">Warning</Badge>
            <Badge tone="danger">Danger</Badge>
          </Row>
        </Section>

        <Section title="Spinners">
          <Row>
            <Spinner className="size-4 text-accent" label="Loading" />
            <Spinner className="size-6 text-ink-soft" label="Loading larger" />
            <Button loading>With button</Button>
          </Row>
        </Section>

        <Section title="Tooltips">
          <Row>
            <Tooltip label="Re-runs the last backup">
              <Button leadingIcon={<RotateCw className="size-3.5" />}>Hover me</Button>
            </Tooltip>
            <Tooltip label="Opens below" side="bottom">
              <Badge tone="info">Focusable hint</Badge>
            </Tooltip>
          </Row>
        </Section>

        <Section title="Skeletons">
          <div className="space-y-2">
            <Skeleton className="h-3 w-1/2" />
            <Skeleton className="h-3 w-5/6" />
            <Skeleton className="h-3 w-2/3" />
          </div>
        </Section>

        <Section title="Progress">
          <div className="space-y-3">
            <ProgressBar value={0} label="Idle" />
            <ProgressBar value={37} label="Uploading" />
            <ProgressBar value={100} label="Complete" />
          </div>
        </Section>

        <Section title="Backup statuses">
          <Row>
            {ALL_BACKUP_STATUSES.map((status) => (
              <StatusBadge key={status} status={status} />
            ))}
          </Row>
        </Section>

        <Section title="Toasts">
          <Row>
            <Button onClick={() => toast("info", "Heads up", "This is an info toast.")}>
              Info
            </Button>
            <Button
              variant="primary"
              onClick={() => toast("success", "Backup complete", "acme/api saved.")}
            >
              Success
            </Button>
            <Button
              variant="danger"
              onClick={() =>
                toast("error", "Backup failed", "Check the log for details.")
              }
            >
              Error
            </Button>
          </Row>
        </Section>
      </div>
    </div>
  );
}

function Section({ title, children }: { title: string; children: ReactNode }) {
  return (
    <Card>
      <CardHeader>
        <span className="text-xs font-medium text-ink-soft">{title}</span>
      </CardHeader>
      <CardBody className="space-y-3">{children}</CardBody>
    </Card>
  );
}

function Row({ children }: { children: ReactNode }) {
  return <div className="flex flex-wrap items-center gap-2">{children}</div>;
}
