import * as React from "react";
import { Check, Copy } from "lucide-react";
import { useI18n } from "@/i18n/i18n";
import { cn } from "@/shared/lib/cn";

const SAID_MS = 1500;

/** Copies `text` and says so in its own place. */
export function CopyButton({ text, className }: { text: string; className?: string }) {
  const { t } = useI18n();
  const [copied, setCopied] = React.useState(false);
  React.useEffect(() => {
    if (!copied) return;
    const timer = window.setTimeout(() => setCopied(false), SAID_MS);
    return () => window.clearTimeout(timer);
  }, [copied]);
  const label = t(copied ? "service.copied" : "service.copy");
  return (
    <button type="button" data-testid="copy" aria-label={label} title={label}
      onClick={() => void navigator.clipboard.writeText(text).then(() => setCopied(true))}
      className={cn("grid size-7 shrink-0 cursor-pointer place-items-center rounded-full text-text-2 outline-none transition-colors duration-100 hover:bg-white/[0.09] hover:text-foreground focus-visible:shadow-glow [&_svg]:size-3.5", copied && "text-success hover:text-success", className)}>
      {copied ? <Check /> : <Copy />}
    </button>
  );
}
