import * as React from "react";
import { Search, X } from "lucide-react";
import { useI18n } from "@/i18n/i18n";
import { cn } from "@/shared/lib/cn";
import { Input } from "./input";

interface SearchInputProps {
  value: string;
  onValue: (value: string) => void;
  /** What is searched: the placeholder and the name of the field. */
  label: string;
  inputRef?: React.RefObject<HTMLInputElement | null>;
  className?: string;
  testId?: string;
}

/** The search of a page; Escape or the cross empties it. */
export function SearchInput({ value, onValue, label, inputRef, className, testId }: SearchInputProps) {
  const { t } = useI18n();
  return (
    <div className={cn("relative min-w-[120px] flex-1", className)}>
      <Search className="pointer-events-none absolute top-1/2 left-3 size-4 -translate-y-1/2 text-text-3" />
      <Input
        ref={inputRef}
        value={value}
        onChange={(event) => onValue(event.target.value)}
        onKeyDown={(event) => event.key === "Escape" && onValue("")}
        placeholder={label}
        aria-label={label}
        data-testid={testId}
        className="h-9 truncate pr-8 pl-9"
      />
      {value && (
        <button type="button" aria-label={t("search.clear")} onClick={() => onValue("")} className="absolute top-1/2 right-2.5 -translate-y-1/2 cursor-pointer text-text-3 hover:text-foreground">
          <X className="size-3.5" />
        </button>
      )}
    </div>
  );
}
