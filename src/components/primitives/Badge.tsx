import type { ComponentPropsWithRef } from "react";
import { cn } from "@/lib/cn";

type Tone = "neutral" | "info" | "success" | "warning" | "danger";

const TONES: Record<Tone, string> = {
  neutral: "bg-overlay text-ink-soft",
  info: "bg-accent/15 text-accent",
  success: "bg-ok/15 text-ok",
  warning: "bg-warn/15 text-warn",
  danger: "bg-bad/15 text-bad",
};

export interface BadgeProps extends ComponentPropsWithRef<"span"> {
  tone?: Tone;
}

export function Badge({ tone = "neutral", className, children, ...rest }: BadgeProps) {
  return (
    <span
      className={cn(
        "inline-flex items-center gap-1 rounded-full px-2 py-0.5 text-[11px] font-semibold",
        TONES[tone],
        className,
      )}
      {...rest}
    >
      {children}
    </span>
  );
}
