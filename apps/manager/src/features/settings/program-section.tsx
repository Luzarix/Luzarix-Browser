import { Download } from "lucide-react";
import { useI18n } from "@/i18n/i18n";
import type { UpdateMode } from "@/shared/api/program";
import { percent, stageText } from "@/shared/lib/program-update";
import { useProgram } from "@/shared/lib/use-program";
import { Card } from "@/shared/ui/card";
import { Field } from "@/shared/ui/input";
import { ProgramActions } from "@/shared/ui/program-actions";
import { Progress } from "@/shared/ui/progress";
import { Segmented } from "@/shared/ui/segmented";

const MODES: UpdateMode[] = ["auto", "ask", "off"];

/** Updates of the program: the manager, the service and the command line come as one, from the project's releases. */
export function ProgramSection() {
  const { t } = useI18n();
  const { view, setMode } = useProgram();
  if (!view) return null;
  const { update, preferences, version } = view;
  if (update.stage === "off") {
    return (
      <Card lit icon={Download} title={t("settings.program")}>
        <p className="text-[13px] text-text-2">{t("settings.program_none")}</p>
      </Card>
    );
  }
  return (
    <Card lit icon={Download} title={t("settings.program")}>
      <Field label={t("settings.program_mode")} hint={t(`settings.program_mode_${preferences.updates}`)}>
        <Segmented value={preferences.updates} onChange={setMode}
          options={MODES.map((mode) => ({ value: mode, label: t(`settings.program_label_${mode}`) }))} />
      </Field>
      <div className="flex items-center justify-between gap-4">
        <span data-testid="program-stage" className="text-[13px] text-soft">{stageText(t, update, version)}</span>
        <ProgramActions update={update} />
      </div>
      {update.stage === "downloading" && <Progress percent={percent(update)} />}
      {update.stage === "available" && update.notes && (
        <p className="max-h-40 overflow-y-auto text-[12.5px] whitespace-pre-wrap text-text-2 select-text">{update.notes}</p>
      )}
    </Card>
  );
}
