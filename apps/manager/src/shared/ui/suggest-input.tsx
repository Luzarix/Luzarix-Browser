import * as React from "react";
import { Popover as Primitive } from "radix-ui";
import { matching, moved } from "@/shared/lib/choices";
import { cn } from "@/shared/lib/cn";
import { ChoiceList, LIST_SURFACE, type Choice } from "./choice-list";
import { Input } from "./input";

/** The list never scrolls: typing narrows it. */
const SHOWN = 8;

interface SuggestInputProps extends Omit<React.ComponentProps<"input">, "value" | "onChange"> {
  value: string;
  suggestions: Choice[];
  onValue: (value: string) => void;
}

/** A text field that offers what was used before; anything else can be typed. */
export function SuggestInput({ value, suggestions, onValue, ...props }: SuggestInputProps) {
  const id = React.useId();
  const [open, setOpen] = React.useState(false);
  const [active, setActive] = React.useState(-1);
  const chosen = suggestions.some((each) => each.value === value);
  const shown = matching(suggestions, chosen ? "" : value).slice(0, SHOWN);
  const visible = open && shown.length > 0;
  const pick = (next: string) => {
    onValue(next);
    setOpen(false);
  };
  const onKeyDown = (event: React.KeyboardEvent) => {
    const next = event.key.startsWith("Arrow") ? moved(active, shown.length, event.key) : null;
    if (next !== null) {
      setActive(next);
      setOpen(true);
    } else if (visible && event.key === "Enter" && shown[active]) pick(shown[active].value);
    else if (visible && event.key === "Escape") setOpen(false);
    else return;
    event.preventDefault();
    event.stopPropagation();
  };
  return (
    <Primitive.Root open={visible} onOpenChange={setOpen}>
      <Primitive.Anchor asChild>
        <Input role="combobox" aria-expanded={visible} aria-controls={id} aria-activedescendant={visible && shown[active] ? `${id}-${active}` : undefined} value={value} {...props} onKeyDown={onKeyDown}
          onFocus={() => setOpen(true)} onClick={() => setOpen(true)} onBlur={() => setOpen(false)}
          onChange={(event) => {
            onValue(event.target.value);
            setActive(-1);
            setOpen(true);
          }} />
      </Primitive.Anchor>
      <Primitive.Portal>
        <Primitive.Content align="start" sideOffset={6} onOpenAutoFocus={(event) => event.preventDefault()} onCloseAutoFocus={(event) => event.preventDefault()}
          className={cn(LIST_SURFACE, "w-(--radix-popover-trigger-width)")}>
          <ChoiceList id={id} choices={shown} value={value} active={active} onActive={setActive} onPick={pick} />
        </Primitive.Content>
      </Primitive.Portal>
    </Primitive.Root>
  );
}
