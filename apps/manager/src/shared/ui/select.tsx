import * as React from "react";
import { Popover as Primitive } from "radix-ui";
import { ChevronDown, Search } from "lucide-react";
import { useI18n } from "@/i18n/i18n";
import { matching, moved, startingWith } from "@/shared/lib/choices";
import { cn } from "@/shared/lib/cn";
import { ChoiceList, LIST_SURFACE, type Choice } from "./choice-list";
import { controlClass } from "./input";

/** Longer lists have a search. */
const SEARCH_FROM = 9;

interface SelectProps<T extends string> {
  value: string;
  choices: Choice<T>[];
  onChange: (value: T) => void;
  /** Shown while `value` is none of the choices. */
  placeholder?: string;
  disabled?: boolean;
  className?: string;
  /** The name checks of the interface find it by. */
  testId?: string;
  "aria-label"?: string;
}

function SearchLine(props: React.ComponentProps<"input">) {
  return (
    <div className="relative shrink-0 border-b border-white/[0.08]">
      <Search className="pointer-events-none absolute top-1/2 left-3 size-3.5 -translate-y-1/2 text-text-3" />
      <input spellCheck={false} autoComplete="off" className="h-9 w-full bg-transparent pr-3 pl-8 text-[13px] placeholder:text-text-3 focus:outline-none" {...props} />
    </div>
  );
}

/** The open list: arrows, Home, End and letters move the highlight, Enter picks it. */
function Panel<T extends string>({ value, choices, onPick }: Pick<SelectProps<T>, "value" | "choices"> & { onPick: (value: T) => void }) {
  const { t } = useI18n();
  const id = React.useId();
  const [query, setQuery] = React.useState("");
  const [active, setActive] = React.useState(() => Math.max(0, choices.findIndex((choice) => choice.value === value)));
  const searchable = choices.length >= SEARCH_FROM;
  const shown = matching(choices, query);
  // Told by the control that has the focus: the search, or the list where there is none.
  const highlighted = shown[active] && `${id}-${active}`;
  const onKeyDown = (event: React.KeyboardEvent) => {
    const next = moved(active, shown.length, event.key);
    const picks = event.key === "Enter" || (event.key === " " && !searchable);
    if (next !== null) setActive(next);
    else if (picks && shown[active]) onPick(shown[active].value);
    else if (!searchable && event.key.length === 1 && !event.ctrlKey) setActive(startingWith(shown, active, event.key));
    else return;
    event.preventDefault();
  };
  return (
    <div {...(searchable ? {} : { tabIndex: 0, role: "group", "aria-activedescendant": highlighted })} onKeyDown={onKeyDown} className="flex min-h-0 flex-col focus:outline-none">
      {searchable && (
        <SearchLine value={query} placeholder={t("select.search")} aria-label={t("select.search")} aria-controls={id} aria-activedescendant={highlighted}
          onChange={(event) => {
            setQuery(event.target.value);
            setActive(0);
          }} />
      )}
      {shown.length === 0 && <p className="px-3 py-3 text-[13px] text-text-3">{t("select.nothing")}</p>}
      <ChoiceList id={id} choices={shown} value={value} active={active} onActive={setActive} onPick={onPick} />
    </div>
  );
}

/** A dropdown: the chosen value on a button, the choices on a panel under it. */
export function Select<T extends string>({ value, choices, onChange, placeholder, disabled, className, testId, ...aria }: SelectProps<T>) {
  const [open, setOpen] = React.useState(false);
  const chosen = choices.find((choice) => choice.value === value);
  const pick = (next: T) => {
    setOpen(false);
    if (next !== value) onChange(next);
  };
  return (
    <Primitive.Root modal open={open} onOpenChange={setOpen}>
      <Primitive.Trigger role="combobox" aria-expanded={open} disabled={disabled} data-testid={testId} data-value={value} {...aria}
        onKeyDown={(event) => {
          if (event.key !== "ArrowDown" && event.key !== "ArrowUp") return;
          event.preventDefault();
          setOpen(true);
        }}
        className={cn(
          controlClass,
          "group flex cursor-pointer items-center gap-2 text-left disabled:cursor-default disabled:opacity-45 data-[state=open]:border-brand-400",
          className,
        )}
      >
        {chosen?.icon && <span className="flex size-4 shrink-0 items-center justify-center text-text-2 [&_svg]:size-4">{chosen.icon}</span>}
        <span className={cn("min-w-0 flex-1 truncate", !chosen && "text-text-3")}>{chosen?.label ?? placeholder ?? value}</span>
        <ChevronDown className="size-4 shrink-0 text-text-3 transition-transform duration-100 ease-lx group-data-[state=open]:rotate-180" />
      </Primitive.Trigger>
      <Primitive.Portal>
        <Primitive.Content align="start" sideOffset={6} collisionPadding={12}
          className={cn(LIST_SURFACE, "max-h-[min(320px,var(--radix-popover-content-available-height))] max-w-[min(440px,92vw)] min-w-(--radix-popover-trigger-width)")}>
          <Panel value={value} choices={choices} onPick={pick} />
        </Primitive.Content>
      </Primitive.Portal>
    </Primitive.Root>
  );
}
