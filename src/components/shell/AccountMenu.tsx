import { useEffect, useRef, useState } from "react";
import { ChevronDown, LogOut } from "lucide-react";
import type { AuthSession } from "@/lib/bindings/AuthSession";
import { signOut } from "@/lib/auth-commands";
import { cn } from "@/lib/cn";
import { useAuthStore } from "@/stores/auth";
import { toast } from "@/stores/toasts";

export function AccountMenu({ session }: { session: AuthSession }) {
  const setSnapshot = useAuthStore((store) => store.setSnapshot);
  const [open, setOpen] = useState(false);
  const container = useRef<HTMLDivElement>(null);

  useEffect(() => {
    if (!open) return;

    function onPointerDown(event: PointerEvent): void {
      if (container.current && !container.current.contains(event.target as Node)) {
        setOpen(false);
      }
    }
    function onKeyDown(event: KeyboardEvent): void {
      if (event.key === "Escape") setOpen(false);
    }

    document.addEventListener("pointerdown", onPointerDown);
    document.addEventListener("keydown", onKeyDown);
    return () => {
      document.removeEventListener("pointerdown", onPointerDown);
      document.removeEventListener("keydown", onKeyDown);
    };
  }, [open]);

  function doSignOut(): void {
    setOpen(false);
    void signOut()
      .then(setSnapshot)
      .catch((error: unknown) => {
        toast(
          "error",
          "Could not sign out",
          error instanceof Error ? error.message : "Unknown error",
        );
      });
  }

  return (
    <div ref={container} className="relative">
      <button
        type="button"
        aria-haspopup="menu"
        aria-label="Account menu"
        aria-expanded={open}
        onClick={() => {
          setOpen((value) => !value);
        }}
        className="flex items-center gap-1 rounded-full p-0.5 pr-1 text-ink-soft transition-colors hover:bg-overlay focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-accent"
      >
        {session.avatarUrl ? (
          <img
            src={session.avatarUrl}
            alt=""
            className="size-8 rounded-full bg-overlay"
          />
        ) : (
          <span className="grid size-8 place-items-center rounded-full bg-ink text-[13px] font-bold text-surface">
            {session.login.charAt(0).toUpperCase()}
          </span>
        )}
        <ChevronDown
          className={cn("size-3.5 transition-transform", open && "rotate-180")}
          aria-hidden="true"
        />
      </button>

      {open ? (
        <div
          role="menu"
          className="absolute right-0 top-full z-50 mt-2 w-56 overflow-hidden rounded-card border border-line bg-raised shadow-xl"
        >
          <div className="flex items-center gap-2 border-b border-line px-3 py-2.5">
            {session.avatarUrl ? (
              <img
                src={session.avatarUrl}
                alt=""
                className="size-8 rounded-full bg-overlay"
              />
            ) : null}
            <div className="min-w-0">
              <div className="truncate text-xs font-medium text-ink">
                {session.displayName || session.login}
              </div>
              <div className="truncate text-[11px] text-ink-muted">@{session.login}</div>
            </div>
          </div>
          <button
            type="button"
            role="menuitem"
            onClick={doSignOut}
            className="flex w-full items-center gap-2 px-3 py-2 text-left text-xs text-ink-soft transition-colors hover:bg-overlay hover:text-ink focus-visible:bg-overlay focus-visible:outline-none"
          >
            <LogOut className="size-3.5" aria-hidden="true" />
            Sign out
          </button>
        </div>
      ) : null}
    </div>
  );
}
