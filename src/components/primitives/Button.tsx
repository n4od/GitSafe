import type { ComponentPropsWithRef, ReactNode } from "react";
import { cn } from "@/lib/cn";
import { Spinner } from "@/components/primitives/Spinner";

type Variant = "primary" | "secondary" | "ghost" | "danger";
type Size = "sm" | "md";

const VARIANTS: Record<Variant, string> = {
  primary:
    "bg-accent text-white shadow-[0_8px_18px_-8px_rgba(255,77,46,0.65)] hover:brightness-[1.06] active:brightness-95",
  secondary:
    "border border-line-strong bg-raised text-ink shadow-[0_1px_2px_rgba(20,22,26,0.04)] hover:bg-overlay active:bg-raised dark:shadow-none",
  ghost: "text-ink-soft hover:bg-overlay hover:text-ink active:bg-overlay",
  danger: "bg-bad text-surface hover:brightness-[1.06] active:brightness-95",
};

const SIZES: Record<Size, string> = {
  sm: "h-8 gap-1.5 px-3 text-xs",
  md: "h-9 gap-2 px-3.5 text-[13px]",
};

export interface ButtonProps extends ComponentPropsWithRef<"button"> {
  variant?: Variant;
  size?: Size;
  loading?: boolean;
  leadingIcon?: ReactNode;
}

export function Button({
  variant = "secondary",
  size = "md",
  loading = false,
  leadingIcon,
  className,
  children,
  disabled,
  type = "button",
  ...rest
}: ButtonProps) {
  return (
    <button
      type={type}
      disabled={disabled ?? loading}
      aria-busy={loading ? true : undefined}
      className={cn(
        "inline-flex select-none items-center justify-center rounded-control font-semibold tracking-[-0.01em]",
        "transition-[filter,background-color,color,box-shadow] duration-150",
        "disabled:pointer-events-none disabled:opacity-50",
        "focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-accent focus-visible:ring-offset-2 focus-visible:ring-offset-surface",
        VARIANTS[variant],
        SIZES[size],
        className,
      )}
      {...rest}
    >
      {loading ? <Spinner className="size-3.5" /> : leadingIcon}
      {children}
    </button>
  );
}
