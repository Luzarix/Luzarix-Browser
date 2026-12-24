import * as React from "react";
import { Check } from "lucide-react";
import { cn } from "@/shared/lib/cn";

/** One choice of a list. */
export interface Choice<T extends string = string> {
  value: T;
  label: string;
  /** Shown small at the end of the row; the search finds it too. */
  note?: string;
  icon?: React.ReactNode;
}

/** The surface a list of choices opens on. */
export const LIST_SURFACE =
  "z-[60] flex origin-(--radix-popover-content-transform-origin) animate-pop flex-col overflow-hidden rounded-[12px] border border-white/10 bg-popover shadow-e3 focus:outline-none";

interface ChoiceListProps<T extends string> {
  id: string;
  choices: Choice<T>[];
  /** The value chosen now: it carries the tick. */
  value?: string;
  /** The highlighted row, moved by the keys and the pointer. */
  active: number;
  onActive: (index: number) => void;
  onPick: (value: T) => void;
}

function Row<T extends string>({ choice, chosen, active, ...props }: { choice: Choice<T>; chosen: boolean; active: boolean } & React.ComponentProps<"div">) {
  const row = React.useRef<HTMLDivElement>(null);
  React.useEffect(() => {
    if (active) row.current?.scrollIntoView({ block: "nearest" });
  }, [active]);
  return (
    <div ref={row} role="option" aria-selected={chosen} data-value={choice.value} data-active={active || undefined}
      className={cn(
        "flex h-8 shrink-0 cursor-pointer items-center gap-2 rounded-[8px] px-2.5 text-[13px] [contain-intrinsic-size:auto_32px] [content-visibility:auto]",
        active && "bg-white/[0.07]",
        chosen ? "text-foreground" : "text-foreground/85",
      )}
      {...props}
    >
      {choice.icon && <span className="flex size-4 shrink-0 items-center justify-center text-text-2 [&_svg]:size-4">{choice.icon}</span>}
      <span className="min-w-0 flex-1 truncate">{choice.label}</span>
      {choice.note && <span className="shrink-0 text-[12px] text-text-3">{choice.note}</span>}
      <Check className={cn("size-3.5 shrink-0 text-brand-400", !chosen && "invisible")} />
    </div>
  );
}

/** The rows of a dropdown: one highlighted, the chosen one ticked. */
export function ChoiceList<T extends string>({ id, choices, value, active, onActive, onPick }: ChoiceListProps<T>) {
  return (
    <div id={id} role="listbox" className="min-h-0 flex-1 overflow-y-auto overscroll-contain p-1">
      {choices.map((choice, index) => (
        <Row key={choice.value} id={`${id}-${index}`} choice={choice} chosen={choice.value === value} active={index === active}
          onPointerMove={() => index !== active && onActive(index)}
          // The control that opened the list keeps the focus.
          onPointerDown={(event) => event.preventDefault()}
          onClick={() => onPick(choice.value)} />
      ))}
    </div>
  );
}
