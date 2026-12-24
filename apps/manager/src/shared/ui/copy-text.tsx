import { Copy } from "lucide-react";
import { useI18n } from "@/i18n/i18n";
import { Button } from "./button";
import { useToast } from "./toaster";

/** A line of text to read and copy (a folder, a code), with a Copy button. */
export function CopyText({ text, testId }: { text: string; testId?: string }) {
  const { t } = useI18n();
  const toast = useToast();
  const copy = async () => {
    await navigator.clipboard.writeText(text);
    toast(t("service.copied"));
  };
  return (
    <div className="lx-well flex h-10 items-center gap-2 rounded-[12px] pr-1 pl-3.5">
      <code data-testid={testId} className="min-w-0 flex-1 truncate font-mono text-[13px] text-text-2 select-text" title={text}>{text}</code>
      <Button variant="ghost" size="icon-sm" aria-label={t("service.copy")} title={t("service.copy")} onClick={() => void copy()}>
        <Copy />
      </Button>
    </div>
  );
}
