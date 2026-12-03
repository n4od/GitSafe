import { ShieldCheck } from "lucide-react";
import { AuthPanel } from "@/components/auth/AuthPanel";
import { Dashboard } from "@/components/dashboard/Dashboard";
import { useSession } from "@/stores/auth";

/** Landing route: sign-in while signed out, the dashboard once signed in. */
export function Home() {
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

  return <Dashboard />;
}
