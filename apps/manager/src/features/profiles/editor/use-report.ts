import * as React from "react";
import { editorApi } from "@/shared/api/editor";
import type { ValidationReport } from "@/shared/api/types";
import { stableText } from "./sections";
import type { EditedSections } from "./use-editor";

/** Edits settle this long before the validator is asked. */
const SETTLE_MS = 250;

/** The validator's report of the draft (model, locale, network), asked again whenever they change. Locale rules
 * compare with `exit`, the country of the proxy's exit; the other profiles are held against `id`, the one edited. */
export function useReport(draft: Pick<EditedSections, "device" | "locale" | "network"> | null, exit?: string, id?: string): ValidationReport | null {
  const [entry, setEntry] = React.useState<{ key: string; report: ValidationReport } | null>(null);
  const device = draft?.device;
  const key = draft && device ? stableText([id, device, draft.locale, draft.network]) : "";
  React.useEffect(() => {
    if (!draft || !device) return;
    let live = true;
    const timer = window.setTimeout(async () => {
      try {
        const report = await editorApi.validate(device, draft.locale, draft.network, exit, id);
        if (live) setEntry({ key, report });
      } catch {
        // A model the service cannot read gets no report; the save tells why.
      }
    }, SETTLE_MS);
    return () => {
      live = false;
      window.clearTimeout(timer);
    };
    // `key` stands for the draft's checked sections.
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [key, exit]);
  return entry?.key === key ? entry.report : (entry?.report ?? null);
}
