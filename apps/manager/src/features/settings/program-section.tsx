import * as React from "react";
import { Download } from "lucide-react";
import { useI18n } from "@/i18n/i18n";
import { subscribe } from "@/shared/api/events";
import { programApi, type ProgramView, type UpdateMode, type UpdateStage } from "@/shared/api/program";
import { Button } from "@/shared/ui/button";
import { Card } from "@/shared/ui/card";
import { Field } from "@/shared/ui/input";
import { Progress } from "@/shared/ui/progress";
import { Segmented } from "@/shared/ui/segmented";
import { percent, stageText } from "./program-update";

const MODES: UpdateMode[] = ["auto", "ask", "off"];

/** The program's version, choice of updates and the update under way. */
function useProgram() {
  const [view, setView] = React.useState<ProgramView | null>(null);
  React.useEffect(() => {
    let live = true;
    programApi.info().then((read) => {
      if (live) setView(read);
    }, () => undefined);
    const stop = subscribe(() => programApi.stage((update) => setView((current) => current && { ...current, update })));
    return () => {
      live = false;
      stop();
    };
  }, []);
  const setMode = (updates: UpdateMode) => {
    setView((current) => current && { ...current, preferences: { updates } });
    void programApi.setMode(updates);
  };
  return { view, setMode };
}

/** What can be done at a stage. */
function Actions({ update }: { update: UpdateStage }) {
  const { t } = useI18n();
  if (update.stage === "available") {
    return <Button data-testid="program-download" size="sm" onClick={() => void programApi.download()}>{t("settings.program_download")}</Button>;
  }
  if (update.stage === "ready") {
    return <Button data-testid="program-install" size="sm" onClick={() => void programApi.install()}>{t("settings.program_install")}</Button>;
  }
  const busy = update.stage === "checking" || update.stage === "downloading";
  return (
    <Button data-testid="program-check" size="sm" variant="secondary" disabled={busy} onClick={() => void programApi.check()}>
      {t("settings.program_check")}
    </Button>
  );
}

/** Updates of the program: the manager, the service and the command line come as one, from the project's releases. */
export function ProgramSection() {
  const { t } = useI18n();
  const { view, setMode } = useProgram();
  if (!view) return null;
  const { update, preferences, version } = view;
  if (update.stage === "off") {
    return (
      <Card hue="violet" icon={Download} title={t("settings.program")}>
        <p className="text-[13px] text-text-2">{t("settings.program_none")}</p>
      </Card>
    );
  }
  return (
    <Card hue="violet" icon={Download} title={t("settings.program")}>
      <Field label={t("settings.program_mode")} hint={t(`settings.program_mode_${preferences.updates}`)}>
        <Segmented value={preferences.updates} onChange={setMode}
          options={MODES.map((mode) => ({ value: mode, label: t(`settings.program_label_${mode}`) }))} />
      </Field>
      <div className="flex items-center justify-between gap-4">
        <span data-testid="program-stage" className="text-[13px] text-soft">{stageText(t, update, version)}</span>
        <Actions update={update} />
      </div>
      {update.stage === "downloading" && <Progress percent={percent(update)} />}
      {update.stage === "available" && update.notes && (
        <p className="max-h-40 overflow-y-auto text-[12.5px] whitespace-pre-wrap text-text-2 select-text">{update.notes}</p>
      )}
    </Card>
  );
}
