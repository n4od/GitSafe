import { useState } from "react";
import { LogIn, ShieldAlert } from "lucide-react";
import { DeviceCodeCard } from "@/components/auth/DeviceCodeCard";
import { Button } from "@/components/primitives/Button";
import { Card, CardBody, CardHeader } from "@/components/primitives/Card";
import { Spinner } from "@/components/primitives/Spinner";
import { cancelSignIn, openVerificationUri, startSignIn } from "@/lib/auth-commands";
import { useAuthStore } from "@/stores/auth";
import { toast } from "@/stores/toasts";

function messageOf(error: unknown): string {
  return error instanceof Error ? error.message : "Something went wrong.";
}

/** The signed-out surface: configuration hint, sign-in, or the device code. */
export function AuthPanel() {
  const snapshot = useAuthStore((store) => store.snapshot);
  const setSnapshot = useAuthStore((store) => store.setSnapshot);
  const [busy, setBusy] = useState(false);

  if (!snapshot) {
    return (
      <div className="flex items-center gap-2 text-xs text-ink-muted">
        <Spinner className="size-4" />
        Checking sign-in…
      </div>
    );
  }

  if (!snapshot.configured) {
    return (
      <Card className="w-full max-w-md">
        <CardHeader>
          <ShieldAlert className="size-4 text-warn" aria-hidden="true" />
          <span className="text-xs font-medium text-ink-soft">
            Sign-in is not configured
          </span>
        </CardHeader>
        <CardBody className="space-y-2 text-xs leading-5 text-ink-soft">
          <p>
            Set{" "}
            <code className="selectable rounded bg-overlay px-1">
              GITSAFE_GITHUB_CLIENT_ID
            </code>{" "}
            to a GitHub OAuth App&apos;s Client ID, then restart.
          </p>
          <p>Enable device flow on that app.</p>
        </CardBody>
      </Card>
    );
  }

  function start(): void {
    setBusy(true);
    void startSignIn()
      .then(setSnapshot)
      .catch((error: unknown) => {
        toast("error", "Could not start sign-in", messageOf(error));
      })
      .finally(() => {
        setBusy(false);
      });
  }

  function cancel(): void {
    void cancelSignIn()
      .then(setSnapshot)
      .catch((error: unknown) => {
        toast("error", "Could not cancel sign-in", messageOf(error));
      });
  }

  const state = snapshot.state;

  switch (state.phase) {
    case "awaitingUser":
    case "polling":
      return (
        <DeviceCodeCard
          userCode={state.userCode}
          verificationUri={state.verificationUri}
          expiresAt={state.expiresAt}
          polling={state.phase === "polling"}
          onOpen={() => {
            void openVerificationUri(state.verificationUri).catch((error: unknown) => {
              toast("error", "Could not open the browser", messageOf(error));
            });
          }}
          onCancel={cancel}
        />
      );
    case "failed":
      return (
        <ErrorCard
          title="Sign-in failed"
          message={state.message}
          onRetry={start}
          busy={busy}
        />
      );
    case "denied":
      return (
        <ErrorCard
          title="Sign-in was denied"
          message="You cancelled the request on GitHub."
          onRetry={start}
          busy={busy}
        />
      );
    case "expired":
      return (
        <ErrorCard
          title="The code expired"
          message="The sign-in code timed out before it was approved."
          onRetry={start}
          busy={busy}
        />
      );
    default:
      return <SignInCard onStart={start} busy={busy} />;
  }
}

function SignInCard({ onStart, busy }: { onStart: () => void; busy: boolean }) {
  return (
    <Card className="w-full max-w-md">
      <CardHeader>
        <LogIn className="size-4 text-ink-muted" aria-hidden="true" />
        <span className="text-xs font-medium text-ink-soft">Connect GitHub</span>
      </CardHeader>
      <CardBody className="space-y-3">
        <p className="text-xs leading-5 text-ink-soft">
          GitSafe uses the device flow — there is no password or token to paste. Approve
          the code in your browser.
        </p>
        <Button variant="primary" loading={busy} onClick={onStart}>
          Sign in with GitHub
        </Button>
      </CardBody>
    </Card>
  );
}

function ErrorCard({
  title,
  message,
  onRetry,
  busy,
}: {
  title: string;
  message: string;
  onRetry: () => void;
  busy: boolean;
}) {
  return (
    <Card className="w-full max-w-md">
      <CardHeader>
        <ShieldAlert className="size-4 text-bad" aria-hidden="true" />
        <span className="text-xs font-medium text-ink-soft">{title}</span>
      </CardHeader>
      <CardBody className="space-y-3">
        <p className="text-xs leading-5 text-ink-soft">{message}</p>
        <Button variant="primary" loading={busy} onClick={onRetry}>
          Try again
        </Button>
      </CardBody>
    </Card>
  );
}
