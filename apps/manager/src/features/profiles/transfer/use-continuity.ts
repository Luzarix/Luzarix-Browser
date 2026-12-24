import * as React from "react";
import { useI18n } from "@/i18n/i18n";
import { editorApi } from "@/shared/api/editor";
import type { ProfileRow } from "@/shared/api/types";
import { useToast } from "@/shared/ui/toaster";
import { awaited, forgetContinuity } from "./continuity";

const ATTEMPTS = 30;
const PERIOD_MS = 1000;

/** Asks until the service has compared the profile; null when it does not within half a minute. */
async function reported(id: string): Promise<number | null> {
  for (let attempt = 0; attempt < ATTEMPTS; attempt += 1) {
    const info = await editorApi.get(id).catch(() => null);
    if (info?.continuity) return info.continuity.differences.length;
    await new Promise((resolve) => setTimeout(resolve, PERIOD_MS));
  }
  return null;
}

/** Says how an imported profile's first start compared with the sender's. */
export function useContinuityNotice(rows: ProfileRow[]): void {
  const { t, tp } = useI18n();
  const toast = useToast();
  const asking = React.useRef(new Set<string>());
  React.useEffect(() => {
    const ids = awaited();
    for (const row of rows) {
      if (row.status !== "running" || !ids.has(row.id) || asking.current.has(row.id)) continue;
      asking.current.add(row.id);
      void reported(row.id).then((differences) => {
        asking.current.delete(row.id);
        if (differences === null) return;
        forgetContinuity(row.id);
        if (differences === 0) toast(t("continuity.toast_complete", { name: row.name }));
        else toast(tp("continuity.toast_differences", differences, { name: row.name }), "error");
      });
    }
  }, [rows, t, tp, toast]);
}
