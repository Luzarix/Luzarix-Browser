import * as React from "react";
import { DropdownMenu as Primitive } from "radix-ui";
import { Check, ChevronRight } from "lucide-react";
import { cn } from "@/shared/lib/cn";

export interface MenuItem {
  label: string;
  icon?: React.ComponentType<{ className?: string; style?: React.CSSProperties }>;
  /** Colour of its icon, where it means something. */
  tint?: string;
  danger?: boolean;
  disabled?: boolean;
  /** A line above it: another kind of action begins. */
  apart?: boolean;
  /** It is so now. */
  checked?: boolean;
  /** What opens beside it. */
  items?: MenuItem[];
  onSelect?: () => void;
}

/** One line of a menu. */
export const MENU_ITEM =
  "flex h-9 cursor-pointer items-center gap-2.5 rounded-[9px] px-2.5 text-[13px] text-soft outline-none select-none data-[highlighted]:bg-brand-400/16 data-[highlighted]:text-foreground data-[state=open]:bg-brand-400/16 data-[disabled]:cursor-default data-[disabled]:opacity-40";

/** A menu as long as the window lets it be; the rest scrolls. */
const SURFACE = "lx-popover z-[65] max-h-[min(440px,var(--radix-dropdown-menu-content-available-height))] min-w-[210px] max-w-[320px] origin-(--radix-dropdown-menu-content-transform-origin) animate-pop overflow-y-auto p-1.5";

function Look({ item }: { item: MenuItem }) {
  return (
    <>
      {item.icon && <item.icon style={item.tint ? { color: item.tint } : undefined} className={cn("size-4 shrink-0", !item.danger && "text-brand-300")} />}
      <span className="min-w-0 flex-1 truncate">{item.label}</span>
      {item.checked && <Check className="size-3.5 shrink-0 text-brand-300" />}
    </>
  );
}

function Item({ item }: { item: MenuItem }) {
  const look = cn(MENU_ITEM, item.danger && "text-danger data-[highlighted]:bg-danger/16 data-[highlighted]:text-danger");
  return (
    <>
      {item.apart && <Primitive.Separator className="mx-2 my-1 h-px bg-white/[0.08]" />}
      {item.items ? (
        <Primitive.Sub>
          <Primitive.SubTrigger disabled={item.disabled} className={look}>
            <Look item={item} />
            <ChevronRight className="-mr-1 size-3.5 shrink-0 text-text-3" />
          </Primitive.SubTrigger>
          <Primitive.Portal>
            <Primitive.SubContent sideOffset={8} alignOffset={-7} collisionPadding={8} className={SURFACE}>
              {item.items.map((each, index) => <Item key={index} item={each} />)}
            </Primitive.SubContent>
          </Primitive.Portal>
        </Primitive.Sub>
      ) : (
        <Primitive.Item disabled={item.disabled} onSelect={item.onSelect} className={look} {...(item.checked === undefined ? {} : { role: "menuitemradio", "aria-checked": item.checked })}>
          <Look item={item} />
        </Primitive.Item>
      )}
    </>
  );
}

/** Gives the focus back to what had it before the menu, unless something chosen in the menu took it. */
function useOpener(open: boolean) {
  const opener = React.useRef<Element | null>(null);
  React.useLayoutEffect(() => {
    if (open) opener.current = document.activeElement;
  }, [open]);
  return (event: Event) => {
    event.preventDefault();
    const idle = !document.activeElement || document.activeElement === document.body;
    if (idle && opener.current instanceof HTMLElement) opener.current.focus({ preventScroll: true });
  };
}

/**
 * One dropdown shared by many rows: it opens under `anchor` (the rectangle of the button that asked for it, or the
 * point of a right click), so a table of thousands of rows carries no menu of its own in each row.
 */
export function AnchoredMenu({ anchor, align = "end", items, onClose }: {
  anchor: DOMRect | null; align?: "start" | "end"; items: MenuItem[]; onClose: () => void;
}) {
  const refocus = useOpener(anchor !== null);
  const style: React.CSSProperties | undefined = anchor
    ? { position: "fixed", left: anchor.left, top: anchor.top, width: anchor.width, height: anchor.height, pointerEvents: "none" }
    : undefined;
  return (
    <Primitive.Root open={anchor !== null} onOpenChange={(open) => !open && onClose()} modal={false}>
      <Primitive.Trigger asChild>
        <span aria-hidden style={style} />
      </Primitive.Trigger>
      <Primitive.Portal>
        <Primitive.Content align={align} sideOffset={6} collisionPadding={8} onCloseAutoFocus={refocus} className={SURFACE}>
          {items.map((item, index) => <Item key={index} item={item} />)}
        </Primitive.Content>
      </Primitive.Portal>
    </Primitive.Root>
  );
}
