import * as React from "react";
import { cn } from "@/shared/lib/cn";
import { LONGEST_NAME } from "./list";

interface NameFieldProps {
  /** The name a folder has now; without it a new one is named. */
  name?: string;
  label: string;
  placeholder?: string;
  /** Why it cannot be this name, in words. */
  problemOf: (name: string) => string | null;
  onDone: (name: string) => void;
  onCancel: () => void;
}

/** A name typed in its own place in the list: Enter or a click elsewhere takes it, Esc leaves all as it was. */
export function NameField({ name = "", label, placeholder, problemOf, onDone, onCancel }: NameFieldProps) {
  const [value, setValue] = React.useState(name);
  const ended = React.useRef(false);
  const problem = problemOf(value);
  const end = (keep: boolean) => {
    if (ended.current) return;
    ended.current = true;
    const next = value.trim();
    if (keep && next !== "" && next !== name && !problem) onDone(next);
    else onCancel();
  };
  const onKeyDown = (event: React.KeyboardEvent) => {
    event.stopPropagation();
    if (event.key === "Escape") end(false);
    // A name that cannot be stays in the field, with the reason under it.
    if (event.key === "Enter" && !problem) end(true);
  };
  return (
    <span className="relative min-w-0 flex-1">
      <input autoFocus data-testid="folder-name" aria-label={label} aria-invalid={problem !== null} placeholder={placeholder} value={value} maxLength={LONGEST_NAME}
        spellCheck={false} autoComplete="off" onChange={(event) => setValue(event.target.value)} onFocus={(event) => event.target.select()} onKeyDown={onKeyDown} onBlur={() => end(true)}
        className={cn("lx-well h-7 w-full rounded-[8px] px-2 text-[13px] text-foreground placeholder:text-text-3 focus:shadow-glow focus:outline-none", problem ? "border-danger/70" : "focus:border-brand-400")} />
      {problem && <span role="alert" className="absolute top-full left-0 z-10 mt-1 rounded-[8px] border border-danger/40 bg-surface-2 px-2 py-1 text-[11.5px] leading-tight text-danger shadow-e2">{problem}</span>}
    </span>
  );
}
