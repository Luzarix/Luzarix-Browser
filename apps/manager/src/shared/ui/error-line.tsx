import { useI18n } from "@/i18n/i18n";
import type { CommandError } from "@/shared/api/types";
import { cn } from "@/shared/lib/cn";
import { errorDetail, errorReport, errorText } from "@/shared/lib/error-text";
import { CopyButton } from "./copy-button";

/** An error where it happened: its text can be selected, and copied with what the service said. */
export function ErrorLine({ error, lead, className }: {
  error: CommandError;
  /** What did not work, before the reason. */
  lead?: string;
  className?: string;
}) {
  const { t } = useI18n();
  return (
    <div role="alert" title={errorDetail(t, error)} className={cn("flex min-w-0 items-center gap-1 text-[12px] text-warning", className)}>
      <p className="min-w-0 cursor-text break-words select-text">{[lead, errorText(t, error)].filter(Boolean).join(" ")}</p>
      <CopyButton text={errorReport(t, error)} className="-my-1.5" />
    </div>
  );
}
