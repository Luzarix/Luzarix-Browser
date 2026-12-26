import * as React from "react";
import { cn } from "@/shared/lib/cn";

/** The look of every text control: a well that lights up under the pointer and glows on focus. */
export const controlClass =
  "lx-well h-10 w-full rounded-[12px] px-3.5 text-[14px] text-foreground transition-[border-color,box-shadow] duration-100 placeholder:text-text-3 hover:border-brand-300/45 focus:border-brand-400 focus:shadow-glow focus:outline-none disabled:opacity-50";

/** The name above a control. */
const LABEL = "text-[13px] font-medium text-soft";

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
      <span className={LABEL}>{label}</span>
      {children}
      {error ? <span className="text-[12px] text-danger">{error}</span> : hint && <span className="text-[12px] text-text-3">{hint}</span>}
    </label>
  );
}

export function Input({ className, ...props }: React.ComponentProps<"input">) {
  return <input className={cn(controlClass, className)} spellCheck={false} autoComplete="off" {...props} />;
}

/** Several lines of text; `mono` for addresses and lists. */
export function TextArea({ mono, className, ...props }: React.ComponentProps<"textarea"> & { mono?: boolean }) {
  return <textarea className={cn(controlClass, "block h-auto min-h-20 py-2.5", mono && "font-mono text-[12.5px] leading-5", className)} {...props} />;
}

/** Like `Field`, for something that is not a control: a label element would pass clicks on to its first button. */
export function Line({ label, hint, children, className }: { label: string; hint?: string; children: React.ReactNode; className?: string }) {
  return (
    <div className={cn("flex flex-col gap-1.5", className)}>
      <span className={LABEL}>{label}</span>
      {children}
      {hint && <span className="text-[12px] text-text-3">{hint}</span>}
    </div>
  );
}
