import type { ReactNode } from "react";
import { GitSafeMark } from "@/components/shell/GitSafeMark";

interface TitleBarProps {
  actions?: ReactNode;
}

/**
 * Window chrome. The native title bar is kept (`decorations: true`), so this is
 * an in-app header rather than a drag region.
 */
export function TitleBar({ actions }: TitleBarProps) {
  return (
    <header className="flex h-16 shrink-0 items-center gap-3 border-b border-line bg-chrome px-6">
      <div className="grid size-9 place-items-center rounded-[11px] bg-accent text-white shadow-[0_6px_16px_-6px_rgba(255,77,46,0.65)]">
        <GitSafeMark className="size-9" />
      </div>
      <span className="font-display text-[17px] font-extrabold tracking-[-0.03em] text-ink">
        Git<span className="text-accent">Safe</span>
      </span>
      {actions ? (
        <div className="ml-auto flex items-center gap-2.5">{actions}</div>
      ) : null}
    </header>
  );
}
