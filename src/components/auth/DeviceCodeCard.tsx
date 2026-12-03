import { useEffect, useState } from "react";
import { Check, Copy, ExternalLink, X } from "lucide-react";
import { Button } from "@/components/primitives/Button";
import { Card, CardBody, CardHeader } from "@/components/primitives/Card";
import { Spinner } from "@/components/primitives/Spinner";

interface DeviceCodeCardProps {
  userCode: string;
  verificationUri: string;
  expiresAt: string;
  polling: boolean;
  onOpen: () => void;
  onCancel: () => void;
}

function secondsLeft(expiresAt: string): number {
  return Math.max(0, Math.floor((new Date(expiresAt).getTime() - Date.now()) / 1000));
}

/** Shows the code the user must type, a countdown, and a way out. */
export function DeviceCodeCard({
  userCode,
  verificationUri,
  expiresAt,
  polling,
  onOpen,
  onCancel,
}: DeviceCodeCardProps) {
  const [copied, setCopied] = useState(false);
  const [, setTick] = useState(0);

  useEffect(() => {
    const timer = window.setInterval(() => setTick((tick) => tick + 1), 1000);
    return () => window.clearInterval(timer);
  }, []);

  const remaining = secondsLeft(expiresAt);

  const minutes = Math.floor(remaining / 60);
  const seconds = remaining % 60;
  const countdown = `${minutes}:${seconds.toString().padStart(2, "0")}`;

  function copy(): void {
    void navigator.clipboard.writeText(userCode).then(() => {
      setCopied(true);
      window.setTimeout(() => setCopied(false), 1500);
    });
  }

  return (
    <Card className="w-full max-w-md">
      <CardHeader>
        <span className="text-xs font-medium text-ink-soft">
          Approve sign-in on GitHub
        </span>
        <span className="ml-auto tabular-nums text-[11px] text-ink-muted">
          {remaining > 0 ? countdown : "expired"}
        </span>
      </CardHeader>
      <CardBody className="space-y-3">
        <p className="text-xs leading-5 text-ink-soft">
          Enter this code on GitHub to authorize GitSafe:
        </p>
        <div className="flex items-center gap-2">
          <code className="selectable flex-1 rounded-control bg-overlay px-3 py-2 text-center font-mono text-lg tracking-[0.3em] text-ink">
            {userCode}
          </code>
          <Button
            variant="secondary"
            size="sm"
            aria-label="Copy code"
            onClick={copy}
            leadingIcon={
              copied ? <Check className="size-3.5" /> : <Copy className="size-3.5" />
            }
          >
            {copied ? "Copied" : "Copy"}
          </Button>
        </div>
        <div className="flex items-center gap-2">
          <Button
            variant="primary"
            leadingIcon={<ExternalLink className="size-3.5" />}
            onClick={onOpen}
            title={verificationUri}
          >
            Open GitHub
          </Button>
          <Button
            variant="ghost"
            leadingIcon={<X className="size-3.5" />}
            onClick={onCancel}
          >
            Cancel
          </Button>
        </div>
        {polling ? (
          <div className="flex items-center gap-2 text-[11px] text-ink-muted">
            <Spinner className="size-3.5" />
            Waiting for approval…
          </div>
        ) : null}
      </CardBody>
    </Card>
  );
}
