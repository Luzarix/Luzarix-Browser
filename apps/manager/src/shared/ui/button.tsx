import * as React from "react";
import { cva, type VariantProps } from "class-variance-authority";
import { cn } from "@/shared/lib/cn";

/** The Luzarix button: primary, secondary, ghost and destructive, with icon-only sizes. */
export const buttonVariants = cva(
  [
    "relative inline-flex shrink-0 cursor-pointer items-center justify-center gap-2 whitespace-nowrap rounded-full font-medium select-none",
    "transition-[background,box-shadow,color,scale,border-color] duration-200 ease-lx",
    "focus-visible:outline-none focus-visible:shadow-glow disabled:pointer-events-none disabled:opacity-45",
    "active:scale-[0.97] [&_svg]:pointer-events-none [&_svg]:shrink-0",
  ],
  {
    variants: {
      variant: {
        primary: [
          "bg-[linear-gradient(180deg,var(--lx-blue-400),var(--lx-blue-500)_55%,var(--lx-blue-600))] text-white",
          "shadow-[inset_0_1px_0_rgba(255,255,255,.28),0_8px_24px_-10px_rgba(46,91,240,.9)]",
          "hover:shadow-[inset_0_1px_0_rgba(255,255,255,.34),0_0_0_1px_rgba(143,176,255,.35),0_10px_34px_-8px_rgba(46,91,240,.95)]",
        ],
        secondary: [
          "border border-white/10 bg-white/[0.04] text-foreground",
          "shadow-[inset_0_1px_0_rgba(255,255,255,.06)] hover:border-white/20 hover:bg-white/[0.08]",
        ],
        ghost: "text-muted-foreground hover:bg-white/[0.06] hover:text-foreground",
        destructive: "border border-danger/30 bg-danger/10 text-danger hover:bg-danger/20",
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
