import * as React from "react";
import { asCommandError } from "@/shared/api/invoke";
import { transferApi, type ExportInclude, type ExportResult, type TransferMode } from "@/shared/api/transfer";
import type { CommandError } from "@/shared/api/types";
import { recipientCodes, strongPassword, totalsOf, type Totals } from "./transfer";

export type Protect = "recipients" | "password";

export interface ExportForm {
  protect: Protect;
  codes: string;
  password: string;
  mode: TransferMode;
  include: ExportInclude;
  /** Sites whose data stays home. */
  excluded: ReadonlySet<string>;
}

const DEFAULTS: Omit<ExportForm, "password"> = {
  protect: "recipients",
  codes: "",
  mode: "move",
  include: { history: true, passwords: true, proxy: true, extensions: true, caches: false },
  excluded: new Set<string>(),
};

export interface ExportState {
  form: ExportForm;
  change: (patch: Partial<ExportForm>) => void;
  /** Why the form cannot be sent yet (a message key), or null. */
  problem: string | null;
  busy: boolean;
  result: ExportResult | null;
  error: CommandError | null;
  /** Sizes by part and site; null until the service has measured them. */
  totals: Totals | null;
  run: (ids: string[], fileName: string) => Promise<void>;
}

function problemOf(form: ExportForm): string | null {
  if (form.protect === "password") return form.password.length >= 12 ? null : "transfer.password_short";
  const { codes, invalid } = recipientCodes(form.codes);
  if (invalid.length > 0) return "transfer.code_invalid";
  return codes.length === 0 ? "transfer.code_needed" : null;
}

/** What the chosen profiles hold, measured each time the dialog opens. */
function useTotals(ids: string[] | null): Totals | null {
  const [measured, setMeasured] = React.useState<{ key: string; totals: Totals } | null>(null);
  const key = ids?.join(",") ?? "";
  React.useEffect(() => {
    if (!key) return;
    let live = true;
    // Without the sizes the file can still be written.
    transferApi.sizes(key.split(",")).then(
      (preview) => {
        if (live) setMeasured({ key, totals: totalsOf(preview) });
      },
      () => undefined,
    );
    return () => {
      live = false;
    };
  }, [key]);
  return measured && measured.key === key ? measured.totals : null;
}

/** The Transfer dialog's form (a fresh strong password each time it opens) and the export itself. */
export function useExport(ids: string[] | null): ExportState {
  const open = ids !== null;
  const totals = useTotals(ids);
  const [form, setForm] = React.useState<ExportForm>(() => ({ ...DEFAULTS, password: strongPassword() }));
  const [busy, setBusy] = React.useState(false);
  const [result, setResult] = React.useState<ExportResult | null>(null);
  const [error, setError] = React.useState<CommandError | null>(null);
  const [openedFor, setOpenedFor] = React.useState(open);
  if (open !== openedFor) {
    setOpenedFor(open);
    if (open) {
      setForm({ ...DEFAULTS, password: strongPassword() });
      setResult(null);
      setError(null);
    }
  }
  const run = async (ids: string[], fileName: string) => {
    const protect = form.protect === "password" ? { password: form.password } : { recipients: recipientCodes(form.codes).codes };
    setBusy(true);
    setError(null);
    try {
      setResult(await transferApi.export(ids, fileName, form.include, protect, form.mode, [...form.excluded]));
    } catch (thrown) {
      setError(asCommandError(thrown));
    } finally {
      setBusy(false);
    }
  };
  return { form, change: (patch) => setForm((current) => ({ ...current, ...patch })), problem: problemOf(form), busy, result, error, totals, run };
}
