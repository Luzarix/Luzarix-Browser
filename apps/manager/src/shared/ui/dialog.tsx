import * as React from "react";
import { Dialog as Primitive } from "radix-ui";
import { X } from "lucide-react";
import { cn } from "@/shared/lib/cn";

interface DialogProps {
  open: boolean;
  onOpenChange: (open: boolean) => void;
  title: string;
  description?: string;
  /** Beside the title: a choice that changes the whole dialog. */
  aside?: React.ReactNode;
  className?: string;
  /** For dialogs whose parts scroll by themselves. */
  bodyClassName?: string;
  children: React.ReactNode;
  footer?: React.ReactNode;
}

/** A centred glass panel over a dimmed window. */
export function Dialog({ open, onOpenChange, title, description, aside, className, bodyClassName, children, footer }: DialogProps) {
  return (
    <Primitive.Root open={open} onOpenChange={onOpenChange}>
      <Primitive.Portal>
        <Primitive.Overlay className="fixed inset-0 z-50 animate-fade-in bg-abyss/60 backdrop-blur-[6px]" />
        <Primitive.Content
          className={cn(
            "fixed top-1/2 left-1/2 z-50 flex max-h-[90vh] w-[min(560px,92vw)] -translate-x-1/2 -translate-y-1/2 flex-col",
            "lx-dialog animate-rise rounded-xl focus:outline-none",
            className,
          )}
        >
          <div className="flex items-start gap-4 px-6 pt-5">
            <div className="min-w-0 flex-1">
              <Primitive.Title className="text-[17px] font-semibold tracking-tight">{title}</Primitive.Title>
              {description && <Primitive.Description className="mt-1 text-[13px] text-text-2">{description}</Primitive.Description>}
            </div>
            {aside}
            <Primitive.Close className="-mr-2 cursor-pointer rounded-full p-1.5 text-text-2 transition-colors hover:bg-white/[0.12] hover:text-foreground">
              <X className="size-4" />
            </Primitive.Close>
          </div>
          <div className={cn("min-h-0 flex-1 overflow-y-auto px-6 pt-4 pb-5", bodyClassName)}>{children}</div>
          {footer && <div className="flex justify-end gap-2 border-t border-white/[0.1] px-6 py-4">{footer}</div>}
        </Primitive.Content>
      </Primitive.Portal>
    </Primitive.Root>
  );
}
