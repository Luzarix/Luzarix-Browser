import * as React from "react";
import { Dialog as Primitive } from "radix-ui";
import { X } from "lucide-react";
import { useI18n } from "@/i18n/i18n";
import { cn } from "@/shared/lib/cn";
import { IconPlate, type Hue } from "./icon-plate";
import { useDialogOpener } from "./opener";
import { onMessage } from "./toaster";

interface DialogProps {
  open: boolean;
  onOpenChange: (open: boolean) => void;
  title: string;
  description?: string;
  /** What the dialog is about, on a plate beside its title. */
  icon?: React.ComponentType;
  /** What the dialog is lit in; the brand by itself. */
  hue?: Hue;
  /** Beside the title: a choice that changes the whole dialog. */
  aside?: React.ReactNode;
  className?: string;
  /** For dialogs whose parts scroll by themselves. */
  bodyClassName?: string;
  children: React.ReactNode;
  footer?: React.ReactNode;
}

function Head({ title, description, icon: Icon, aside }: Pick<DialogProps, "title" | "description" | "icon" | "aside">) {
  const { t } = useI18n();
  return (
    <div className="flex shrink-0 items-center gap-3.5 px-6 pt-5 pb-1">
      {Icon && <IconPlate size="md" className="size-10 rounded-[12px]"><Icon /></IconPlate>}
      <div className="min-w-0 flex-1">
        <Primitive.Title className="truncate text-[17px] leading-6 font-semibold tracking-[-0.015em]">{title}</Primitive.Title>
        {description && <Primitive.Description className="mt-0.5 text-[13px] text-text-2">{description}</Primitive.Description>}
      </div>
      {aside}
      <Primitive.Close aria-label={t("window.close")} className="-mr-2 grid size-8 shrink-0 cursor-pointer place-items-center self-start rounded-full text-text-2 outline-none transition-colors duration-100 hover:bg-white/[0.09] hover:text-foreground focus-visible:shadow-glow">
        <X className="size-4" />
      </Primitive.Close>
    </div>
  );
}

/** Without a field of its own to begin with, a dialog takes the focus itself, not its first button. */
function focusDialog(event: Event) {
  event.preventDefault();
  (event.currentTarget as HTMLElement).focus();
}

/** A message is read and copied over an open dialog. */
function keepForMessages(event: CustomEvent<{ originalEvent: Event }>) {
  if (onMessage(event.detail.originalEvent.target)) event.preventDefault();
}

/** A lit panel in the middle of the dimmed window: what it is about, its contents, and what can be done at its foot. */
export function Dialog({ open, onOpenChange, title, description, icon, hue = "brand", aside, className, bodyClassName, children, footer }: DialogProps) {
  const refocus = useDialogOpener(open);
  return (
    <Primitive.Root open={open} onOpenChange={onOpenChange}>
      <Primitive.Portal>
        <Primitive.Overlay className="fixed inset-0 z-50 animate-fade-in bg-abyss/70" />
        {/* The dialog is centred by the grid, so that its own `transform` is free for the way in. */}
        <div className="pointer-events-none fixed inset-0 z-50 grid place-items-center">
          <Primitive.Content data-hue={hue} onOpenAutoFocus={focusDialog} onCloseAutoFocus={refocus} onInteractOutside={keepForMessages} {...(description ? {} : { "aria-describedby": undefined })}
            className={cn("lx-dialog pointer-events-auto flex max-h-[90vh] w-[min(560px,92vw)] animate-settle flex-col overflow-hidden rounded-[22px] focus:outline-none", className)}>
            <Head title={title} description={description} icon={icon} aside={aside} />
            <div className={cn("lx-fade-ends min-h-0 flex-1 overflow-y-auto px-6 pt-4 pb-5", bodyClassName)}>{children}</div>
            {footer && <div className="flex shrink-0 items-center justify-end gap-2 border-t border-white/[0.08] bg-ink/25 px-6 py-3.5">{footer}</div>}
          </Primitive.Content>
        </div>
      </Primitive.Portal>
    </Primitive.Root>
  );
}
