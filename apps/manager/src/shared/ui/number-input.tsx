import * as React from "react";
import { Minus, Plus } from "lucide-react";
import { useI18n } from "@/i18n/i18n";
import { cn } from "@/shared/lib/cn";
import { controlClass } from "./input";

interface NumberInputProps {
  value: number;
  min: number;
  max: number;
  onChange: (value: number) => void;
  className?: string;
}

function StepButton({ label, disabled, onStep, className, children }: { label: string; disabled: boolean; onStep: () => void; className: string; children: React.ReactNode }) {
  return (
    <button type="button" tabIndex={-1} aria-label={label} disabled={disabled} onClick={onStep}
      className={cn("grid w-8 shrink-0 cursor-pointer place-items-center self-stretch text-text-3 transition-colors duration-150 hover:text-foreground disabled:cursor-default disabled:opacity-35 [&_svg]:size-3.5", className)}>
      {children}
    </button>
  );
}

/** A whole number between two limits: typed, or changed by the buttons and the arrow keys. What is out of the limits is not taken. */
export function NumberInput({ value, min, max, onChange, className }: NumberInputProps) {
  const { t } = useI18n();
  // What is being typed, while it is not a number to take yet.
  const [typed, setTyped] = React.useState<string | null>(null);
  const take = (next: number) => {
    setTyped(null);
    onChange(Math.min(max, Math.max(min, next)));
  };
  const write = (text: string) => {
    const digits = text.replace(/\D/g, "");
    const number = Number(digits);
    const fits = digits !== "" && number >= min && number <= max;
    setTyped(fits ? null : digits);
    if (fits) onChange(number);
  };
  const onKeyDown = (event: React.KeyboardEvent) => {
    if (event.key !== "ArrowUp" && event.key !== "ArrowDown") return;
    event.preventDefault();
    take(value + (event.key === "ArrowUp" ? 1 : -1));
  };
  return (
    <div className={cn(controlClass, "flex items-center px-0 focus-within:border-brand-400/70 focus-within:shadow-glow", className)}>
      {/* First in the document, so a label around the control belongs to the number and not to a button. */}
      <input role="spinbutton" aria-valuenow={value} aria-valuemin={min} aria-valuemax={max} inputMode="numeric" autoComplete="off" value={typed ?? String(value)}
        onChange={(event) => write(event.target.value)} onKeyDown={onKeyDown} onBlur={() => setTyped(null)}
        className="order-2 min-w-0 flex-1 bg-transparent text-center tabular-nums focus:outline-none" />
      <StepButton className="order-1" label={t("number.less")} disabled={value <= min} onStep={() => take(value - 1)}><Minus /></StepButton>
      <StepButton className="order-3" label={t("number.more")} disabled={value >= max} onStep={() => take(value + 1)}><Plus /></StepButton>
    </div>
  );
}
