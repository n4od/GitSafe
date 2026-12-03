import { cn } from "@/lib/cn";

type Tone = "ok" | "warn" | "bad" | "idle";

const DOTS: Record<Tone, string> = {
  ok: "bg-ok",
  warn: "bg-warn",
  bad: "bg-bad",
  idle: "bg-idle",
};

interface StatusBarProps {
  status?: { tone: Tone; text: string };
  meta?: string;
}

/**
 * The bottom strip. Deliberately terse: it answers "is the app working?" and
 * "what is it?" without competing with the content for attention.
 */
export function StatusBar({ status, meta }: StatusBarProps) {
  const tone = status?.tone ?? "idle";

  return (
    <footer className="flex h-9 shrink-0 items-center gap-2 border-t border-line bg-chrome px-8 text-[11.5px] text-ink-muted">
      <span className={cn("size-[7px] rounded-full", DOTS[tone])} aria-hidden="true" />
      <span className="truncate">{status?.text ?? "Idle"}</span>
      {meta ? (
        <span className="ml-auto whitespace-nowrap tabular-nums">{meta}</span>
      ) : null}
    </footer>
  );
}
