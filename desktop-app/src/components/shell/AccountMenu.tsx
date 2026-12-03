import { LogOut } from "lucide-react";
import { Button } from "@/components/primitives/Button";
import type { AuthSession } from "@/lib/bindings/AuthSession";
import { signOut } from "@/lib/auth-commands";
import { useAuthStore } from "@/stores/auth";
import { toast } from "@/stores/toasts";

export function AccountMenu({ session }: { session: AuthSession }) {
  const setSnapshot = useAuthStore((store) => store.setSnapshot);

  function doSignOut(): void {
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
    <div className="flex items-center gap-2">
      {session.avatarUrl ? (
        <img src={session.avatarUrl} alt="" className="size-6 rounded-full bg-overlay" />
      ) : null}
      <span className="max-w-32 truncate text-xs text-ink-soft">{session.login}</span>
      <Button
        variant="ghost"
        size="sm"
        leadingIcon={<LogOut className="size-3.5" />}
        onClick={doSignOut}
      >
        Sign out
      </Button>
    </div>
  );
}
