import { cn } from "@/lib/cn";
import { useMotionAllowed } from "@/hooks/useMotionAllowed";

interface SkeletonProps {
  className?: string;
}

/** Placeholder while content loads. Stops pulsing when motion is disallowed. */
export function Skeleton({ className }: SkeletonProps) {
  const motion = useMotionAllowed();

  return (
    <div
      aria-hidden="true"
      className={cn("rounded-control bg-overlay", motion && "animate-pulse", className)}
    />
  );
}
