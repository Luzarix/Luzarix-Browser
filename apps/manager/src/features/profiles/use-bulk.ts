import * as React from "react";
import { useI18n } from "@/i18n/i18n";
import type { Outcome } from "@/shared/api/types";
import { errorDetail, errorText } from "@/shared/lib/error-text";
import { useConfirm } from "@/shared/ui/confirm-dialog";
import { useToast } from "@/shared/ui/toaster";
import { useErrorToast } from "@/shared/ui/use-error-toast";
import { TRACK_FROM, useOperations, type OperationKind } from "./operations/use-operations";

/** A bulk call; `override` repeats it with `force` (or `confirm_errors` for a start); `operation` names it. */
export type BulkCall = (ids: string[], override: boolean, operation?: string) => Promise<Outcome[]>;

/** The error kinds the user may override: another program's profiles, and validator errors at start. */
export type Override = "force_required" | "validation_failed";

const CANCELLED = "cancelled";

function useAsk() {
  const { t } = useI18n();
  const confirm = useConfirm();
  return React.useCallback(
    (kind: Override, blocked: Outcome[]) => {
      const owner = blocked.find((outcome) => outcome.error?.detail)?.error?.detail ?? "?";
      const count = blocked.length;
      return kind === "force_required"
        ? confirm({ title: t("force.title"), text: t("force.text", { count, owner }), confirm: t("force.submit") })
        : confirm({ title: t("validation.title"), text: t("validation.text", { count }), confirm: t("validation.submit") });
    },
    [confirm, t],
  );
}

/** Failures in one message (cancelled items are not failures), and how many were cancelled. */
function useReport() {
  const { t, tp } = useI18n();
  const toast = useToast();
  return React.useCallback(
    (outcomes: Outcome[], kind: Override) => {
      const failed = outcomes.filter((outcome) => outcome.error && outcome.error.kind !== kind && outcome.error.kind !== CANCELLED);
      const cancelled = outcomes.filter((outcome) => outcome.error?.kind === CANCELLED).length;
      if (cancelled > 0) toast(tp("operation.cancelled", cancelled));
      if (failed.length === 0) return;
      const error = failed[0].error!;
      const message = errorText(t, error);
      toast(failed.length === 1 ? message : t("failed.summary", { count: failed.length, message }), "error", errorDetail(t, error));
    },
    [t, toast, tp],
  );
}

/**
 * Runs a bulk call with its progress shown when it is long; when some profiles need the user's word (`override`),
 * asks once and repeats the call for them. Returns the outcomes that worked.
 */
export function useBulk() {
  const fail = useErrorToast();
  const operations = useOperations();
  const ask = useAsk();
  const report = useReport();

  const tracked = React.useCallback(
    async (label: OperationKind, ids: string[], call: BulkCall, override: boolean) => {
      const operation = ids.length >= TRACK_FROM ? operations.begin(label, ids.length) : undefined;
      try {
        return await call(ids, override, operation);
      } finally {
        if (operation) operations.end(operation);
      }
    },
    [operations],
  );

  return React.useCallback(
    async (label: OperationKind, ids: string[], call: BulkCall, kind: Override): Promise<Outcome[]> => {
      if (ids.length === 0) return [];
      try {
        const first = await tracked(label, ids, call, false);
        const blocked = first.filter((outcome) => outcome.error?.kind === kind);
        const rest = first.filter((outcome) => outcome.error?.kind !== kind);
        const again = blocked.length > 0 && (await ask(kind, blocked));
        const repeated = again ? await tracked(label, blocked.map((outcome) => outcome.id), call, true) : [];
        const all = [...rest, ...repeated];
        report(all, kind);
        return all.filter((outcome) => !outcome.error);
      } catch (thrown) {
        fail(thrown);
        return [];
      }
    },
    [ask, fail, report, tracked],
  );
}
