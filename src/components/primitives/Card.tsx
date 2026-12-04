import type { ComponentPropsWithRef } from "react";
import { cn } from "@/lib/cn";

export function Card({ className, children, ...rest }: ComponentPropsWithRef<"div">) {
  return (
    <div
      className={cn(
        "rounded-card bg-raised shadow-[0_1px_2px_rgba(20,22,26,0.04)] dark:shadow-none",
        className,
      )}
      {...rest}
    >
      {children}
    </div>
  );
}

export function CardHeader({
  className,
  children,
  ...rest
}: ComponentPropsWithRef<"div">) {
  return (
    <div
      className={cn("flex items-center gap-2 border-b border-line px-4 py-3", className)}
      {...rest}
    >
      {children}
    </div>
  );
}

export function CardBody({ className, children, ...rest }: ComponentPropsWithRef<"div">) {
  return (
    <div className={cn("px-4 py-3", className)} {...rest}>
      {children}
    </div>
  );
}

export function CardFooter({
  className,
  children,
  ...rest
}: ComponentPropsWithRef<"div">) {
  return (
    <div
      className={cn(
        "flex items-center justify-end gap-2 border-t border-line px-4 py-3",
        className,
      )}
      {...rest}
    >
      {children}
    </div>
  );
}
