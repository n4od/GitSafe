import { cn } from "@/lib/cn";

/** GitSafe mark: a shield around a two-commit branch. */
export function GitSafeMark({ className }: { className?: string }) {
  return (
    <svg
      viewBox="0 0 24 24"
      className={cn("size-5", className)}
      fill="none"
      aria-hidden="true"
    >
      <path
        d="M12 2.5 20 6v5.2c0 4.6-3.1 8.2-8 10.3-4.9-2.1-8-5.7-8-10.3V6l8-3.5Z"
        stroke="currentColor"
        strokeWidth="1.6"
        strokeLinejoin="round"
      />
      <circle cx="12" cy="8.8" r="1.4" fill="currentColor" />
      <circle cx="12" cy="15.4" r="1.4" fill="currentColor" />
      <path
        d="M12 10.2v3.5"
        stroke="currentColor"
        strokeWidth="1.6"
        strokeLinecap="round"
      />
    </svg>
  );
}
