import type { I18n } from "@/i18n/i18n";
import type { UpdateStage } from "@/shared/api/program";

/** How much of the download is here, 0-100; null while its size is unknown. */
export function percent(update: Extract<UpdateStage, { stage: "downloading" }>): number | null {
  return update.total ? Math.min(100, Math.floor((update.done / update.total) * 100)) : null;
}

/** One line about where the update stands. */
export function stageText(t: I18n["t"], update: UpdateStage, version: string): string {
  switch (update.stage) {
    case "checking":
      return t("settings.program_checking");
    case "available":
      return t("settings.program_available", { version: update.version });
    case "downloading":
      return t("settings.program_downloading", { version: update.version, percent: percent(update) ?? 0 });
    case "ready":
      return t("settings.program_ready", { version: update.version });
    case "failed":
      return t("settings.program_failed");
    case "latest":
      return t("settings.program_latest", { version });
    default:
      return t("settings.program_version", { version });
  }
}
