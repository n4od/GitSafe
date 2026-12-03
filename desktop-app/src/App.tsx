import { useEffect, useState } from "react";
import { ErrorBoundary } from "@/components/ErrorBoundary";
import { TitleBar } from "@/components/shell/TitleBar";
import { Home } from "@/pages/Home";
import type { SystemInfo } from "@/lib/bindings/SystemInfo";
import { call } from "@/lib/ipc";

/**
 * Foundation shell: window chrome plus the landing page, with the Rust IPC
 * bridge exercised once at startup so a broken backend is visible immediately.
 */
export default function App() {
  const [info, setInfo] = useState<SystemInfo | null>(null);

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
        <TitleBar />
        <main className="min-h-0 flex-1 overflow-auto">
          <Home info={info} />
        </main>
        <footer className="flex h-9 shrink-0 items-center gap-2 border-t border-line bg-chrome px-8 text-[11.5px] text-ink-muted">
          <span className="tabular-nums">
            {info
              ? `GitSafe ${info.app_version} · ${info.os}/${info.arch}`
              : "GitSafe · connecting to the core…"}
          </span>
        </footer>
      </div>
    </ErrorBoundary>
  );
}
