import { useId, useState } from "react";
import type { ReactNode } from "react";
import { cn } from "@/lib/cn";

interface TooltipProps {
  label: string;
  children: ReactNode;
  side?: "top" | "bottom";
  className?: string;
}

/**
 * Supplementary hint on hover or keyboard focus.
 *
 * The wrapper is not focusable itself: focus events bubble, so a focusable
 * child (a button, a link) opens the tooltip without adding an extra tab stop.
 * The child keeps its own accessible name; the tooltip is visual extra.
 */
export function Tooltip({ label, children, side = "top", className }: TooltipProps) {
  const id = useId();
  const [open, setOpen] = useState(false);

  return (
    <span
      className={cn("relative inline-flex", className)}
      onMouseEnter={() => setOpen(true)}
      onMouseLeave={() => setOpen(false)}
      onFocus={() => setOpen(true)}
      onBlur={() => setOpen(false)}
    >
      {children}
      {open ? (
        <span
          id={id}
          role="tooltip"
          className={cn(
            "pointer-events-none absolute left-1/2 z-50 -translate-x-1/2 whitespace-nowrap",
            "rounded-control bg-ink px-2 py-1 text-[11px] font-medium text-surface shadow-lg",
            side === "top" ? "bottom-full mb-1.5" : "top-full mt-1.5",
          )}
        >
          {label}
        </span>
      ) : null}
    </span>
  );
}
