import * as React from "react";
import { cn } from "@/shared/lib/cn";

/** The look of every text control: a well that lights up under the pointer and glows on focus. */
export const controlClass =
  "h-10 w-full rounded-[10px] border border-line bg-surface-2/70 px-3 text-sm text-foreground transition-[border-color,box-shadow] duration-200 ease-lx placeholder:text-text-3 hover:border-brand-300/45 focus:border-brand-400/80 focus:shadow-glow focus:outline-none";

/** A labelled control with an optional hint (or a validator message) under it. */
export function Field({
  label,
  hint,
  error,
  children,
  className,
}: {
  label: string;
  hint?: string;
  error?: string;
  children: React.ReactNode;
  className?: string;
}) {
  return (
    <label className={cn("flex flex-col gap-1.5", className)}>
      <span className="text-[12px] font-medium tracking-wide text-text-2">{label}</span>
      {children}
      {error ? <span className="text-[12px] text-danger">{error}</span> : hint && <span className="text-[12px] text-text-3">{hint}</span>}
    </label>
  );
}

export function Input({ className, ...props }: React.ComponentProps<"input">) {
  return <input className={cn(controlClass, className)} spellCheck={false} autoComplete="off" {...props} />;
}
