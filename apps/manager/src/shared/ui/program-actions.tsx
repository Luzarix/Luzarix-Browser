import { useI18n } from "@/i18n/i18n";
import { programApi, type UpdateStage } from "@/shared/api/program";
import { Button } from "./button";

/** What can be done where the program's update stands. */
export function ProgramActions({ update }: { update: UpdateStage }) {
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
