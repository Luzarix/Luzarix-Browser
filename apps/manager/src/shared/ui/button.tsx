import * as React from "react";
import { cva, type VariantProps } from "class-variance-authority";
import { cn } from "@/shared/lib/cn";

/** The Luzarix button: primary, secondary, ghost and destructive, with icon-only sizes. */
export const buttonVariants = cva(
  [
    "inline-flex shrink-0 cursor-pointer items-center justify-center gap-2 whitespace-nowrap rounded-full font-medium select-none",
    "transition-[background,box-shadow,color,scale,border-color] duration-100",
    "focus-visible:outline-none focus-visible:shadow-glow disabled:pointer-events-none disabled:opacity-45",
    "active:scale-[0.97] [&_svg]:pointer-events-none [&_svg]:shrink-0",
  ],
  {
    variants: {
      variant: {
        primary: [
          "bg-[linear-gradient(180deg,var(--lx-blue-400),var(--lx-blue-500)_55%,var(--lx-blue-600))] text-white",
          "shadow-[inset_0_1px_0_rgba(255,255,255,.2),0_6px_18px_-12px_rgba(46,91,240,.9)]",
          "hover:shadow-[inset_0_1px_0_rgba(255,255,255,.3),0_0_0_1px_rgba(143,176,255,.45)] hover:brightness-110",
        ],
        secondary: [
          "border border-brand-200/14 bg-white/[0.055] text-foreground",
          "hover:border-brand-300/40 hover:bg-brand-400/14",
        ],
        ghost: "text-muted-foreground hover:bg-white/[0.07] hover:text-foreground",
        destructive: "border border-danger/40 bg-danger/15 text-danger hover:border-danger/70 hover:bg-danger/25",
      },
      size: {
        sm: "h-8 px-3.5 text-[13px] [&_svg]:size-3.5",
        md: "h-10 px-5 text-sm [&_svg]:size-4",
        icon: "size-9 [&_svg]:size-[18px]",
        "icon-sm": "size-8 [&_svg]:size-4",
      },
    },
    defaultVariants: { variant: "primary", size: "md" },
  },
);

export interface ButtonProps extends React.ComponentProps<"button">, VariantProps<typeof buttonVariants> {}

export function Button({ className, variant, size, type, ...props }: ButtonProps) {
  return <button type={type ?? "button"} className={cn(buttonVariants({ variant, size }), className)} {...props} />;
}
