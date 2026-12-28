import { RefreshCw, TriangleAlert, Unplug } from "lucide-react";
import { useI18n } from "@/i18n/i18n";
import type { CommandError } from "@/shared/api/types";
import { errorDetail, errorReport, errorText } from "@/shared/lib/error-text";
import { Button } from "./button";
import { CopyButton } from "./copy-button";
import { EmptyState } from "./empty-state";

/** A screen whose contents could not be read: what is wrong, what helps, and another try. */
export function FailedState({ error, onRetry }: { error: CommandError; onRetry: () => void }) {
  const { t } = useI18n();
  const offline = error.kind === "unreachable";
  return (
    <EmptyState icon={offline ? Unplug : TriangleAlert} hue="warning" title={offline ? t("service.offline_title") : errorText(t, error)}
      text={offline ? t("service.offline_text") : errorDetail(t, error)}
      action={
        <>
          <Button variant="secondary" onClick={onRetry}><RefreshCw />{t("service.retry")}</Button>
          <CopyButton text={errorReport(t, error)} className="size-9 [&_svg]:size-4" />
        </>
      } />
  );
}
