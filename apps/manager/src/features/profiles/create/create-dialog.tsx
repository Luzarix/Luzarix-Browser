import * as React from "react";
import { LoaderCircle } from "lucide-react";
import { useI18n } from "@/i18n/i18n";
import type { Draft } from "@/shared/api/types";
import { Button } from "@/shared/ui/button";
import { Dialog } from "@/shared/ui/dialog";
import { Segmented } from "@/shared/ui/segmented";
import { nextName } from "../names";
import { BulkForm } from "./bulk-form";
import { buildDraft, emptyForm, fingerprintRequest, problem, type Form, type Mode } from "./form";
import { SingleForm } from "./single-form";
import { usePreview } from "./use-preview";

interface CreateDialogProps {
  open: boolean;
  onOpenChange: (open: boolean) => void;
  names: string[];
  folders: string[];
  folder?: string;
  onCreate: (draft: Draft) => Promise<boolean>;
}

/** The form, fresh each time the dialog opens (adjusted during render, not in an effect); the mode is kept. */
function useForm(open: boolean, names: string[], folder: string | undefined) {
  const { t } = useI18n();
  const [form, setForm] = React.useState<Form>(() => emptyForm("", ""));
  const [wasOpen, setWasOpen] = React.useState(false);
  if (open !== wasOpen) {
    setWasOpen(open);
    if (open) setForm({ ...emptyForm(nextName(t("create.default_name"), names), folder ?? ""), mode: form.mode });
  }
  const change = React.useCallback((patch: Partial<Form>) => setForm((current) => ({ ...current, ...patch })), []);
  return { form, change };
}

function useRequest(form: Form) {
  const { os, kind, country, likeHost } = form;
  return React.useMemo(() => fingerprintRequest({ os, kind, country, likeHost }), [os, kind, country, likeHost]);
}

/**
 * New profiles in two modes: one profile with every choice and its fingerprint shown before it is created, or many at
 * once, each with its own fingerprint. Many profiles are made in the background: the dialog closes at once and the
 * progress shows above the table.
 */
export function CreateDialog({ open, onOpenChange, names, folders, folder, onCreate }: CreateDialogProps) {
  const { t } = useI18n();
  const { form, change } = useForm(open, names, folder);
  const preview = usePreview(useRequest(form), open && form.mode === "single");
  const [busy, setBusy] = React.useState(false);
  const blocked = problem(form, preview.result?.device ?? null);
  const submit = async () => {
    if (blocked || busy) return;
    const draft = buildDraft(form, names, preview.result?.device ?? null, preview.locks);
    if (form.mode === "bulk") {
      onOpenChange(false);
      await onCreate(draft);
      return;
    }
    setBusy(true);
    const created = await onCreate(draft);
    setBusy(false);
    if (created) onOpenChange(false);
  };
  const modes: { value: Mode; label: string }[] = [
    { value: "single", label: t("create.mode_single") },
    { value: "bulk", label: t("create.mode_bulk") },
  ];
  const footer = (
    <>
      {blocked && blocked !== "create.name" && <span className="mr-auto self-center text-[12px] text-text-3">{t(blocked)}</span>}
      <Button variant="ghost" size="sm" onClick={() => onOpenChange(false)}>{t("confirm.cancel")}</Button>
      <Button size="sm" disabled={blocked !== null || busy} onClick={() => void submit()}>
        {busy && <LoaderCircle className="animate-spin-slow" />}
        {t("create.submit")}
      </Button>
    </>
  );
  const lead = form.mode === "single" ? t("create.lead_single") : t("create.lead_bulk");
  return (
    <Dialog open={open} onOpenChange={onOpenChange} title={t("create.title")} description={lead} footer={footer}
      className={form.mode === "single" ? "w-[min(860px,94vw)]" : "w-[min(600px,94vw)]"}>
      <form onSubmit={(event) => { event.preventDefault(); void submit(); }} className="flex flex-col gap-5">
        <Segmented value={form.mode} options={modes} onChange={(mode) => change({ mode })} />
        {form.mode === "single" ? (
          <SingleForm form={form} onChange={change} folders={folders} preview={preview} />
        ) : (
          <BulkForm form={form} onChange={change} folders={folders} />
        )}
        <button type="submit" hidden />
      </form>
    </Dialog>
  );
}
