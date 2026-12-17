import * as React from "react";
import { editorApi } from "@/shared/api/editor";
import type { Profile, ProfileInfo, ValidationReport } from "@/shared/api/types";
import { stableText } from "./sections";

/** Edits settle this long before the validator is asked. */
const SETTLE_MS = 250;

/** The validator's report of the draft (model, locale, network), asked again whenever they change. Locale rules
 * compare with the proxy's exit country the service pinned at the last start. */
export function useReport(draft: Profile | null, info: ProfileInfo | null): ValidationReport | null {
  const [entry, setEntry] = React.useState<{ key: string; report: ValidationReport } | null>(null);
  const key = draft ? stableText([draft.device, draft.locale, draft.network]) : "";
  const exit = info?.state.resolved?.exit?.country;
  React.useEffect(() => {
    if (!draft) return;
    let live = true;
    const timer = window.setTimeout(async () => {
      try {
        const report = await editorApi.validate(draft.device, draft.locale, draft.network, exit);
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
