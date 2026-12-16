import * as React from "react";
import { DropdownMenu as Primitive } from "radix-ui";
import { cn } from "@/shared/lib/cn";

export interface MenuItem {
  label: string;
  icon?: React.ComponentType<{ className?: string }>;
  danger?: boolean;
  disabled?: boolean;
  onSelect: () => void;
}

function Items({ items }: { items: MenuItem[] }) {
  return items.map((item) => (
    <Primitive.Item
      key={item.label}
      disabled={item.disabled}
      onSelect={item.onSelect}
      className={cn(
        "flex h-8 cursor-pointer items-center gap-2.5 rounded-[8px] px-2.5 text-[13px] outline-none select-none",
        "data-[disabled]:cursor-default data-[disabled]:opacity-40",
        item.danger ? "text-danger data-[highlighted]:bg-danger/12" : "data-[highlighted]:bg-white/[0.07]",
      )}
    >
      {item.icon && <item.icon className="size-4 shrink-0 opacity-80" />}
      {item.label}
    </Primitive.Item>
  ));
}

const CONTENT = "z-50 min-w-[200px] animate-fade-in rounded-[12px] border border-white/10 bg-popover p-1 shadow-e3";

/** A dropdown of actions under a trigger (the trigger is the child, usually an icon button). */
export function Menu({ items, children, align = "end" }: { items: MenuItem[]; children: React.ReactNode; align?: "start" | "end" }) {
  return (
    <Primitive.Root modal={false}>
      <Primitive.Trigger asChild>{children}</Primitive.Trigger>
      <Primitive.Portal>
        <Primitive.Content align={align} sideOffset={6} className={CONTENT}>
          <Items items={items} />
        </Primitive.Content>
      </Primitive.Portal>
    </Primitive.Root>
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
        <Primitive.Content align="end" sideOffset={6} className={CONTENT}>
          <Items items={items} />
        </Primitive.Content>
      </Primitive.Portal>
    </Primitive.Root>
  );
}
