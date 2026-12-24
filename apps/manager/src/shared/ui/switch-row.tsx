import { cn } from "@/shared/lib/cn";
import { Switch } from "./switch";

interface SwitchRowProps {
  label: string;
  hint: string;
  checked: boolean;
  onChange: (on: boolean) => void;
  testId?: string;
  className?: string;
}

/** A setting that is on or off: its name, what it means, and the switch; the whole row turns it. */
export function SwitchRow({ label, hint, checked, onChange, testId, className }: SwitchRowProps) {
  return (
    <label className={cn("flex cursor-pointer items-start justify-between gap-5", className)}>
      <span className="flex flex-col gap-0.5">
        <span className="text-[13px] font-medium text-soft">{label}</span>
        <span className="text-[12px] leading-relaxed text-text-3">{hint}</span>
      </span>
      <Switch data-testid={testId} checked={checked} onCheckedChange={onChange} className="mt-0.5" />
    </label>
  );
}
