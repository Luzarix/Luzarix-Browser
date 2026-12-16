import * as React from "react";
import { Tooltip as Primitive } from "radix-ui";

/** A short label next to an icon control. */
export function Tooltip({ label, side = "top", children }: { label: string; side?: "top" | "right" | "bottom" | "left"; children: React.ReactNode }) {
  return (
    <Primitive.Root delayDuration={350}>
      <Primitive.Trigger asChild>{children}</Primitive.Trigger>
      <Primitive.Portal>
        <Primitive.Content
          side={side}
          sideOffset={8}
          className="z-50 animate-fade-in rounded-[8px] border border-white/10 bg-popover px-2.5 py-1.5 text-xs text-foreground shadow-e3"
        >
          {label}
        </Primitive.Content>
      </Primitive.Portal>
    </Primitive.Root>
  );
}

export const TooltipProvider = Primitive.Provider;
