import { Copy, RefreshCw } from "lucide-react";
import { useI18n } from "@/i18n/i18n";
import type { ExportInclude } from "@/shared/api/transfer";
import type { ProfileRow } from "@/shared/api/types";
import { cn } from "@/shared/lib/cn";
import { errorText } from "@/shared/lib/error-text";
import { Button } from "@/shared/ui/button";
import { CopyText } from "@/shared/ui/copy-text";
import { Dialog } from "@/shared/ui/dialog";
import { Field, Input, controlClass } from "@/shared/ui/input";
import { Segmented } from "@/shared/ui/segmented";
import { Switch } from "@/shared/ui/switch";
import { useToast } from "@/shared/ui/toaster";
import { sizeText, strongPassword, transferFileName } from "./transfer";
import { useExport, type ExportState } from "./use-export";

const PARTS: (keyof ExportInclude)[] = ["history", "passwords", "proxy", "extensions", "caches"];

function Protection({ state }: { state: ExportState }) {
  const { t } = useI18n();
  const toast = useToast();
  const { form, change } = state;
  const copy = async () => {
    await navigator.clipboard.writeText(form.password);
    toast(t("service.copied"));
  };
  return (
    <div className="flex flex-col gap-3">
      <Segmented value={form.protect} onChange={(protect) => change({ protect })}
        options={[{ value: "recipients", label: t("transfer.by_code") }, { value: "password", label: t("transfer.by_password") }]} />
      {form.protect === "recipients" ? (
        <Field label={t("transfer.codes")} hint={t("transfer.codes_hint")}>
          <textarea data-testid="transfer-codes" value={form.codes} rows={2} placeholder="lbr1…" onChange={(event) => change({ codes: event.target.value })}
            className={cn(controlClass, "h-auto min-h-16 py-2 font-mono text-[12px]")} />
        </Field>
      ) : (
        <Field label={t("transfer.password")} hint={t("transfer.password_hint")}>
          <div className="flex gap-2">
            <Input data-testid="transfer-password" value={form.password} className="font-mono text-[13px]" onChange={(event) => change({ password: event.target.value })} />
            <Button variant="ghost" size="icon-sm" className="size-10" aria-label={t("transfer.new_password")} title={t("transfer.new_password")} onClick={() => change({ password: strongPassword() })}><RefreshCw /></Button>
            <Button variant="ghost" size="icon-sm" className="size-10" aria-label={t("service.copy")} title={t("service.copy")} onClick={() => void copy()}><Copy /></Button>
          </div>
        </Field>
      )}
    </div>
  );
}

function Options({ state }: { state: ExportState }) {
  const { t } = useI18n();
  const { form, change } = state;
  return (
    <div className="flex flex-col gap-3">
      <Field label={t("transfer.mode")} hint={t(`transfer.mode_${form.mode}_hint`)}>
        <Segmented value={form.mode} onChange={(mode) => change({ mode })}
          options={[{ value: "move", label: t("transfer.mode_move") }, { value: "copy", label: t("transfer.mode_copy") }]} />
      </Field>
      <div className="grid grid-cols-2 gap-x-4 gap-y-2">
        {PARTS.map((part) => (
          <div key={part} className="flex items-center justify-between gap-3 text-[13px]">
            <span>{t(`transfer.part_${part}`)}</span>
            <Switch checked={form.include[part]} onCheckedChange={(on) => change({ include: { ...form.include, [part]: on } })} />
          </div>
        ))}
      </div>
    </div>
  );
}

/** Stopped profiles into one encrypted, signed `.lbprofile` file in the Downloads folder (plan §4.6). */
export function ExportDialog({ rows, onClose }: { rows: ProfileRow[] | null; onClose: () => void }) {
  const { t, tp } = useI18n();
  const state = useExport(rows !== null);
  const list = rows ?? [];
  const running = list.some((row) => row.status !== "stopped" && row.status !== "crashed");
  const name = transferFileName(list.map((row) => row.name), tp("transfer.file_count", list.length), new Date());
  const blocked = running || state.problem !== null || state.busy;
  const footer = state.result ? <Button onClick={onClose}>{t("transfer.done")}</Button> : (
    <>
      {(state.error || state.problem || running) && (
        <p className="mr-auto self-center text-[12px] text-warning">
          {state.error ? errorText(t, state.error) : running ? t("transfer.stop_first") : t(state.problem ?? "")}
        </p>
      )}
      <Button variant="ghost" onClick={onClose}>{t("editor.cancel")}</Button>
      <Button data-testid="transfer-run" disabled={blocked} onClick={() => void state.run(list.map((row) => row.id), name)}>
        {state.busy ? t("transfer.writing") : t("transfer.run")}
      </Button>
    </>
  );
  return (
    <Dialog open={rows !== null} onOpenChange={(open) => !open && onClose()} title={t("transfer.title")}
      description={tp("transfer.description", list.length)} className="w-[min(620px,94vw)]" footer={footer}>
      {state.result ? (
        <div data-testid="transfer-result" className="flex flex-col gap-2 text-[13px]">
          <p>{t("transfer.written", { size: sizeText(state.result.size_bytes) })}</p>
          <CopyText text={state.result.path} />
          <p className="text-[12px] text-text-3">{state.form.mode === "move" ? t("transfer.moved_note") : t("transfer.copied_note")}</p>
        </div>
      ) : (
        <div className="flex flex-col gap-5">
          <Protection state={state} />
          <Options state={state} />
        </div>
      )}
    </Dialog>
  );
}
