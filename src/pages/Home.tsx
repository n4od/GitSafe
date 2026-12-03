import { ShieldCheck } from "lucide-react";
import { AuthPanel } from "@/components/auth/AuthPanel";
import { Dashboard } from "@/components/dashboard/Dashboard";
import { useSession } from "@/stores/auth";

/** Landing route: sign-in while signed out, the dashboard once signed in. */
export function Home() {
  const session = useSession();

  if (!session) {
    return (
      <div className="h-full overflow-y-auto">
        <div className="grid min-h-full place-items-center px-6 py-10">
          <div className="flex w-full max-w-md flex-col items-center gap-6">
            <div className="flex flex-col items-center gap-3 text-center">
              <div className="grid size-14 place-items-center rounded-[18px] bg-accent text-white shadow-[0_12px_26px_-12px_rgba(255,77,46,0.7)]">
                <ShieldCheck className="size-7" aria-hidden="true" />
              </div>
              <div>
                <h1 className="font-display text-2xl font-extrabold tracking-[-0.03em] text-ink">
                  GitSafe Desktop
                </h1>
                <p className="mt-1 text-[13px] text-ink-soft">
                  Back up your GitHub repositories, locally.
                </p>
              </div>
            </div>
            <AuthPanel />
          </div>
        </div>
      </div>
    );
  }

  return <Dashboard />;
}
