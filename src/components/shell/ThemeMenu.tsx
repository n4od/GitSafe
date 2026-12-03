import { useEffect, useRef, useState } from "react";
import { Check, Monitor, Moon, Sun } from "lucide-react";
import { cn } from "@/lib/cn";
import type { ThemeMode } from "@/lib/theme";
import { useThemeStore } from "@/stores/theme";

const OPTIONS: { mode: ThemeMode; label: string; Icon: typeof Sun }[] = [
  { mode: "system", label: "System", Icon: Monitor },
  { mode: "light", label: "Light", Icon: Sun },
  { mode: "dark", label: "Dark", Icon: Moon },
];

/** Compact appearance switcher: System / Light / Dark. */
export function ThemeMenu() {
  const mode = useThemeStore((store) => store.mode);
  const resolved = useThemeStore((store) => store.resolved);
  const setMode = useThemeStore((store) => store.setMode);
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

  const TriggerIcon = resolved === "dark" ? Moon : Sun;
  const activeLabel =
    mode === "system" ? "System" : resolved === "dark" ? "Dark" : "Light";

  return (
    <div ref={container} className="relative">
      <button
        type="button"
        aria-haspopup="menu"
        aria-label={`Theme: ${activeLabel}`}
        title={`Theme: ${activeLabel}`}
        aria-expanded={open}
        onClick={() => {
          setOpen((value) => !value);
        }}
        className="grid size-8 place-items-center rounded-control text-ink-soft transition-colors hover:bg-overlay hover:text-ink focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-accent"
      >
        <TriggerIcon className="size-4" aria-hidden="true" />
      </button>

      {open ? (
        <div
          role="menu"
          className="absolute right-0 top-full z-50 mt-2 w-40 overflow-hidden rounded-card border border-line bg-raised p-1 shadow-xl"
        >
          {OPTIONS.map(({ mode: value, label, Icon }) => (
            <button
              key={value}
              type="button"
              role="menuitemradio"
              aria-checked={mode === value}
              onClick={() => {
                setMode(value);
                setOpen(false);
              }}
              className={cn(
                "flex w-full items-center gap-2 rounded-control px-2 py-1.5 text-left text-xs transition-colors hover:bg-overlay",
                mode === value ? "text-ink" : "text-ink-soft",
              )}
            >
              <Icon className="size-3.5" aria-hidden="true" />
              <span className="flex-1">{label}</span>
              {mode === value ? (
                <Check className="size-3.5 text-accent" aria-hidden="true" />
              ) : null}
            </button>
          ))}
        </div>
      ) : null}
    </div>
  );
}
