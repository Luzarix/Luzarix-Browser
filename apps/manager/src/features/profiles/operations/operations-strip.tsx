import { CircleCheck, LoaderCircle } from "lucide-react";
import { useI18n } from "@/i18n/i18n";
import { cn } from "@/shared/lib/cn";
import { Button } from "@/shared/ui/button";
import { Progress } from "@/shared/ui/progress";
import { useOperations, type Operation } from "./use-operations";

function OperationLine({ operation, onCancel }: { operation: Operation; onCancel: () => void }) {
  const { t } = useI18n();
  const percent = operation.total > 0 ? (100 * operation.done) / operation.total : 0;
  return (
    <div data-operation={operation.kind} className="flex animate-fade-in flex-col gap-2 px-5 py-2.5">
      <div className="flex items-center gap-2.5 text-[13px]">
        {operation.finished ? (
          <CircleCheck className="size-4 text-success" />
        ) : (
          <LoaderCircle className="size-4 animate-spin-slow text-brand-300" />
        )}
        <span className="font-medium">{t(`operation.${operation.kind}`)}</span>
        <span className="text-text-2 tabular-nums">{t("operation.count", { done: operation.done, total: operation.total })}</span>
        {operation.failed > 0 && <span className="text-danger">{t("operation.failed", { count: operation.failed })}</span>}
        {!operation.finished && (
          <Button size="sm" variant="ghost" disabled={operation.cancelling} onClick={onCancel} className="ml-auto h-7">
            {operation.cancelling ? t("operation.cancelling") : t("operation.cancel")}
          </Button>
        )}
      </div>
      <Progress percent={percent} className={cn("transition-opacity", operation.finished && "opacity-60")} />
    </div>
  );
}

/** Bulk actions under way, in place above the table: what runs, how far it is, and a way to stop it. */
export function OperationsStrip() {
  const { list, cancel } = useOperations();
  if (list.length === 0) return null;
  return (
    <div role="status" className="flex flex-col divide-y divide-white/[0.06] border-t border-line bg-brand-500/[0.09]">
      {list.map((operation) => (
        <OperationLine key={operation.id} operation={operation} onCancel={() => cancel(operation.id)} />
      ))}
    </div>
  );
}
