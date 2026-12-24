import * as React from "react";
import { Dialog as Primitive } from "radix-ui";
import { X } from "lucide-react";
import { cn } from "@/shared/lib/cn";

interface DialogProps {
  open: boolean;
  onOpenChange: (open: boolean) => void;
  title: string;
  description?: string;
  className?: string;
  children: React.ReactNode;
  footer?: React.ReactNode;
}

/** A centred glass panel over a dimmed window. */
export function Dialog({ open, onOpenChange, title, description, className, children, footer }: DialogProps) {
  return (
    <Primitive.Root open={open} onOpenChange={onOpenChange}>
      <Primitive.Portal>
        <Primitive.Overlay className="fixed inset-0 z-50 animate-fade-in bg-abyss/70 backdrop-blur-sm" />
        <Primitive.Content
          className={cn(
            "fixed top-1/2 left-1/2 z-50 flex max-h-[90vh] w-[min(560px,92vw)] -translate-x-1/2 -translate-y-1/2 flex-col",
            "animate-rise rounded-xl border border-white/[0.08] bg-surface-1 shadow-e4 focus:outline-none",
            className,
          )}
        >
          <div className="flex items-start justify-between gap-4 px-6 pt-5">
            <div>
              <Primitive.Title className="text-[17px] font-semibold tracking-tight">{title}</Primitive.Title>
              {description && <Primitive.Description className="mt-1 text-[13px] text-text-2">{description}</Primitive.Description>}
            </div>
            <Primitive.Close className="-mr-2 rounded-full p-1.5 text-text-3 transition-colors hover:bg-white/[0.06] hover:text-foreground">
              <X className="size-4" />
            </Primitive.Close>
          </div>
          <div className="min-h-0 flex-1 overflow-y-auto px-6 pt-4 pb-5">{children}</div>
          {footer && <div className="flex justify-end gap-2 border-t border-white/[0.06] px-6 py-4">{footer}</div>}
        </Primitive.Content>
      </Primitive.Portal>
    </Primitive.Root>
  );
}
