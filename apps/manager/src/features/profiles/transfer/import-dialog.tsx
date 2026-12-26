import { FileDown, FileInput } from "lucide-react";
import { useI18n } from "@/i18n/i18n";
import type { ImportPreview } from "@/shared/api/transfer";
import { errorText } from "@/shared/lib/error-text";
import { dateTime } from "@/shared/lib/format";
import { Button } from "@/shared/ui/button";
import { Chip } from "@/shared/ui/chip";
import { Dialog } from "@/shared/ui/dialog";
import { Field, Input } from "@/shared/ui/input";
import { Segmented } from "@/shared/ui/segmented";
import { Switch } from "@/shared/ui/switch";
import { useToast } from "@/shared/ui/toaster";
import { awaitContinuity } from "./continuity";
import { profileSize, sizeText } from "./transfer";
import { useImport, type ImportState } from "./use-import";
import { useProgress } from "./use-progress";

function Sender({ preview }: { preview: ImportPreview }) {
  const { t, language } = useI18n();
  const { sender } = preview;
  return (
    <div className="lx-group flex flex-col gap-1 p-4 text-[13px]">
      <div className="flex flex-wrap items-center gap-2">
        <span className="text-[14px] font-semibold">{sender.name ?? t("import.sender_unnamed")}</span>
        <Chip tone={sender.trusted ? "success" : sender.known ? "neutral" : "warning"}>
          {t(sender.own ? "import.own" : sender.trusted ? "import.trusted" : sender.known ? "import.known" : "import.unknown")}
        </Chip>
        <span className="text-text-3">{dateTime(preview.created_at, language)}</span>
      </div>
      <code className="font-mono text-[12px] text-text-3 select-text">{sender.key_fingerprint}</code>
      <p className="text-text-2">{t(preview.mode === "move" ? "import.mode_move" : "import.mode_copy")}</p>
    </div>
  );
}

function Contents({ state, preview }: { state: ImportState; preview: ImportPreview }) {
  const { t } = useI18n();
  const existing = preview.profiles.some((profile) => profile.existing_revision !== undefined);
  const extensions = preview.profiles.some((profile) => (profile.extensions ?? []).length > 0);
  return (
    <div className="flex flex-col gap-3">
      <ul data-testid="import-profiles" className="lx-group flex flex-col divide-y divide-white/[0.07]">
        {preview.profiles.map((profile) => (
          <li key={profile.id} className="flex items-center gap-3 px-4 py-2.5 text-[13px]">
            <span className="min-w-0 flex-1 truncate font-medium">{profile.name}</span>
            <span className="text-text-3">{t(`os.${profile.os}`)}</span>
            <span className="w-20 text-right text-text-2">{sizeText(profileSize(profile))}</span>
            <Chip>{profile.existing_revision === undefined ? t("import.new") : t("import.replaces")}</Chip>
          </li>
        ))}
      </ul>
      {(preview.warnings ?? []).map((warning, index) => (
        <p key={index} className="text-[12px] text-warning">{t(warning.message_key, warning.args)}</p>
      ))}
      {existing && (
        <Field label={t("import.on_conflict")} hint={t(`import.on_conflict_${state.onConflict}`)}>
          <Segmented value={state.onConflict} onChange={(onConflict) => state.set({ onConflict })}
            options={[{ value: "update", label: t("import.update") }, { value: "copy", label: t("import.copy") }]} />
        </Field>
      )}
      {extensions && (
        <div className="flex items-center justify-between gap-3 text-[13px]">
          <span>{t("import.extensions")}</span>
          <Switch checked={state.extensions} onCheckedChange={(on) => state.set({ extensions: on })} />
        </div>
      )}
    </div>
  );
}

/** A `.lbprofile` file: its path (or one dropped onto the window) and password, the preview, then Add. */
export function ImportDialog({ path, onClose }: { path: string | null; onClose: () => void }) {
  const { t, tp } = useI18n();
  const toast = useToast();
  const state = useImport(path);
  const percent = useProgress("profile.import_progress", state.busy === "adding" ? state.path.trim() : null);
  const adding = percent === null ? t("import.adding") : t("import.adding_percent", { percent });
  const add = async () => {
    const result = await state.add();
    if (!result) return;
    awaitContinuity(result.profiles.map((profile) => profile.id));
    toast(tp("import.added", result.profiles.length));
    onClose();
  };
  const footer = (
    <>
      {state.error && <p className="mr-auto self-center text-[12px] text-warning">{errorText(t, state.error)}</p>}
      <Button variant="ghost" onClick={onClose}>{t("editor.cancel")}</Button>
      {state.preview ? (
        <Button data-testid="import-add" className="tabular-nums" disabled={state.busy !== null} onClick={() => void add()}>{state.busy === "adding" ? adding : t("import.add")}</Button>
      ) : (
        <Button data-testid="import-open" disabled={!state.path.trim() || state.busy !== null} onClick={() => void state.open()}>{t("import.open")}</Button>
      )}
    </>
  );
  return (
    <Dialog open={path !== null} onOpenChange={(open) => !open && onClose()} icon={FileInput} title={t("import.title")} description={t("import.description")}
      className="w-[min(620px,94vw)]" footer={footer}>
      <div className="flex flex-col gap-4">
        <Field label={t("import.file")} hint={t("import.file_hint")}>
          <Input data-testid="import-path" value={state.path} placeholder={"C:\\…\\profiles.lbprofile"} className="font-mono text-[13px]" onChange={(event) => state.set({ path: event.target.value })} />
        </Field>
        <Field label={t("import.password")} hint={t("import.password_hint")}>
          <Input data-testid="import-password" value={state.password} type="password" onChange={(event) => state.set({ password: event.target.value })} />
        </Field>
        {state.preview ? (
          <div className="flex flex-col gap-4 border-t border-white/[0.09] pt-4">
            <Sender preview={state.preview} />
            <Contents state={state} preview={state.preview} />
          </div>
        ) : (
          <p className="flex items-center justify-center gap-2 rounded-[14px] border border-dashed border-brand-200/25 bg-ink/25 p-4 text-[13px] text-text-2"><FileDown className="size-4 text-brand-300" />{t("import.drop")}</p>
        )}
      </div>
    </Dialog>
  );
}
