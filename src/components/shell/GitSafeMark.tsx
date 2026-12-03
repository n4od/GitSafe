import { useId } from "react";
import { cn } from "@/lib/cn";

/**
 * GitSafe mark: a solid shield with a three-commit branch knocked out of it, so
 * the surface behind the mark (the title bar's coral tile) shows through the
 * branch. Same geometry as the app icon — see `src-tauri/icons/icon-source.svg`.
 */
export function GitSafeMark({ className }: { className?: string }) {
  const maskId = `gitsafe-branch-${useId().replace(/:/g, "")}`;

  return (
    <svg
      viewBox="0 0 512 512"
      className={cn("size-5", className)}
      fill="none"
      aria-hidden="true"
    >
      <defs>
        <mask id={maskId}>
          <rect width="512" height="512" fill="#ffffff" />
          <circle cx="200" cy="186" r="30" fill="#000000" />
          <circle cx="200" cy="346" r="30" fill="#000000" />
          <circle cx="312" cy="256" r="30" fill="#000000" />
          <path
            d="M200 186 V346"
            stroke="#000000"
            strokeWidth="26"
            strokeLinecap="round"
          />
          <path
            d="M200 186 L312 256"
            stroke="#000000"
            strokeWidth="26"
            strokeLinecap="round"
          />
        </mask>
      </defs>
      <path
        d="M256 86 L404 148 V264 C404 350 340 406 256 434 C172 406 108 350 108 264 V148 Z"
        fill="currentColor"
        mask={`url(#${maskId})`}
      />
    </svg>
  );
}
