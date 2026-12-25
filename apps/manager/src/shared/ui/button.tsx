import * as React from "react";
import { cva, type VariantProps } from "class-variance-authority";
import { cn } from "@/shared/lib/cn";

/** The Luzarix button: primary, secondary, ghost and destructive. `md` is for headers and the feet of dialogs, `sm` for
 * what stands inside a card; both have icon-only sizes. */
export const buttonVariants = cva(
  [
    "inline-flex shrink-0 cursor-pointer items-center justify-center gap-2 whitespace-nowrap rounded-full text-[13px] font-medium select-none",
    "transition-[background-color,box-shadow,color,scale,border-color] duration-100 ease-lx-soft",
    "focus-visible:outline-none focus-visible:shadow-glow disabled:pointer-events-none disabled:opacity-45",
    "active:scale-[0.97] [&_svg]:pointer-events-none [&_svg]:shrink-0",
  ],
  {
    variants: {
      variant: {
        primary: [
          "bg-[linear-gradient(180deg,var(--lx-blue-400),var(--lx-blue-500)_55%,var(--lx-blue-600))] text-white",
          "shadow-[inset_0_1px_0_rgba(255,255,255,.28),0_8px_22px_-12px_rgba(46,91,240,.9)]",
          "hover:shadow-[inset_0_1px_0_rgba(255,255,255,.36),0_0_0_1px_rgba(143,176,255,.5),0_10px_26px_-10px_rgba(46,91,240,1)]",
        ],
        secondary: [
          "border border-white/12 bg-white/[0.055] text-foreground shadow-[inset_0_1px_0_rgba(255,255,255,.06)]",
          "hover:border-brand-300/45 hover:bg-brand-400/16",
        ],
        ghost: "text-text-2 hover:bg-white/[0.08] hover:text-foreground",
        destructive: "border border-danger/35 bg-danger/12 text-danger hover:border-danger hover:bg-danger hover:text-ink",
      },
      size: {
        sm: "h-8 px-3.5 [&_svg]:size-3.5",
        md: "h-9 px-4 [&_svg]:size-4",
        icon: "size-9 [&_svg]:size-4",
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
