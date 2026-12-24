import * as React from "react";
import { DropdownMenu as Primitive } from "radix-ui";
import { cn } from "@/shared/lib/cn";

export interface MenuItem {
  label: string;
  icon?: React.ComponentType<{ className?: string }>;
  danger?: boolean;
  disabled?: boolean;
  /** A line above it: another kind of action begins. */
  apart?: boolean;
  onSelect: () => void;
}

/** One line of a menu. */
export const MENU_ITEM =
  "flex h-9 cursor-pointer items-center gap-2.5 rounded-[9px] px-2.5 text-[13px] text-soft outline-none select-none data-[highlighted]:bg-brand-400/16 data-[highlighted]:text-foreground data-[disabled]:cursor-default data-[disabled]:opacity-40";

function Item({ item }: { item: MenuItem }) {
  return (
    <>
      {item.apart && <Primitive.Separator className="mx-2 my-1 h-px bg-white/[0.08]" />}
      <Primitive.Item disabled={item.disabled} onSelect={item.onSelect}
        className={cn(MENU_ITEM, item.danger && "text-danger data-[highlighted]:bg-danger/16 data-[highlighted]:text-danger")}>
        {item.icon && <item.icon className={cn("size-4 shrink-0", !item.danger && "text-brand-300")} />}
        {item.label}
      </Primitive.Item>
    </>
  );
}

/**
 * One dropdown shared by many rows: it opens under `anchor` (the rectangle of the button that asked for it), so a
 * table of thousands of rows carries no menu of its own in each row.
 */
export function AnchoredMenu({ anchor, items, onClose }: { anchor: DOMRect | null; items: MenuItem[]; onClose: () => void }) {
  const style: React.CSSProperties | undefined = anchor
    ? { position: "fixed", left: anchor.left, top: anchor.top, width: anchor.width, height: anchor.height, pointerEvents: "none" }
    : undefined;
  return (
    <Primitive.Root open={anchor !== null} onOpenChange={(open) => !open && onClose()} modal={false}>
      <Primitive.Trigger asChild>
        <span aria-hidden style={style} />
      </Primitive.Trigger>
      <Primitive.Portal>
        <Primitive.Content align="end" sideOffset={6} className="lx-popover z-50 min-w-[210px] origin-(--radix-dropdown-menu-content-transform-origin) animate-pop p-1.5">
          {items.map((item) => <Item key={item.label} item={item} />)}
        </Primitive.Content>
      </Primitive.Portal>
    </Primitive.Root>
  );
}
