import { useEffect, useState } from "react";
import { ErrorBoundary } from "@/components/ErrorBoundary";
import { Button } from "@/components/primitives/Button";
import { Toaster } from "@/components/primitives/Toast";
import { AccountMenu } from "@/components/shell/AccountMenu";
import { StatusBar } from "@/components/shell/StatusBar";
import { TitleBar } from "@/components/shell/TitleBar";
import { useAuthBridge } from "@/hooks/useAuthBridge";
import { useBackupBridge } from "@/hooks/useBackupBridge";
import type { SystemInfo } from "@/lib/bindings/SystemInfo";
import { call } from "@/lib/ipc";
import { navigate, useRoute } from "@/lib/router";
import { Home } from "@/pages/Home";
import { KitchenSink } from "@/pages/KitchenSink";
import { useSession } from "@/stores/auth";

/**
 * App shell: window chrome, the routed content region, the status strip and
 * the global toast region. The Rust IPC bridge is exercised once at startup so
 * a broken backend is visible immediately.
 */
export default function App() {
  const [info, setInfo] = useState<SystemInfo | null>(null);
  const route = useRoute();
  const session = useSession();
  const gallery = import.meta.env.DEV && route.name === "kitchen-sink";

  useAuthBridge();
  useBackupBridge();

  useEffect(() => {
    let cancelled = false;
    void call<SystemInfo>("system_info")
      .then((next) => {
        if (!cancelled) setInfo(next);
      })
      .catch((error: unknown) => {
        console.error("system_info failed", error);
      });
    return () => {
      cancelled = true;
    };
  }, []);

  return (
    <ErrorBoundary>
      <div className="flex h-full flex-col bg-surface text-ink">
        <TitleBar
          actions={
            <>
              {import.meta.env.DEV ? (
                <Button
                  variant="ghost"
                  size="sm"
                  onClick={() => {
                    navigate(gallery ? "/" : "/kitchen-sink");
                  }}
                >
                  {gallery ? "Back" : "Gallery"}
                </Button>
              ) : null}
              {session ? <AccountMenu session={session} /> : null}
            </>
          }
        />
        <main className="min-h-0 flex-1 overflow-auto">
          {gallery ? <KitchenSink /> : <Home info={info} />}
        </main>
        <StatusBar
          status={{
            tone: session ? "ok" : "idle",
            text: session
              ? `Signed in as ${session.login}`
              : info
                ? "Signed out"
                : "Connecting to the core…",
          }}
          meta={info ? `GitSafe ${info.app_version} · ${info.os}/${info.arch}` : ""}
        />
        <Toaster />
      </div>
    </ErrorBoundary>
  );
}
