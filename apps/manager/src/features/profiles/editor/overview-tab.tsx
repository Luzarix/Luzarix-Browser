import { RefreshCw } from "lucide-react";
import { useI18n } from "@/i18n/i18n";
import type { Profile, ValidationReport } from "@/shared/api/types";
import { cn } from "@/shared/lib/cn";
import { Button } from "@/shared/ui/button";
import { Chip, type ChipTone } from "@/shared/ui/chip";
import { gpuName, shortSeed } from "../create/describe";
import { ContinuityCard } from "./continuity-card";
import { FindingLines } from "./fingerprint-tab";
import { MetaCard } from "./meta-card";
import type { Editor } from "./use-editor";

export function scoreTone(report: ValidationReport): ChipTone {
  if (report.findings.some((finding) => finding.level === "error")) return "danger";
  return report.score >= 90 ? "success" : "warning";
}

function Row({ label, value }: { label: string; value: string }) {
  return (
    <div className="grid grid-cols-[120px_1fr] gap-2 py-1 text-[13px]">
      <span className="text-text-3">{label}</span>
      <span className="min-w-0 break-words">{value}</span>
    </div>
  );
}

function Summary({ profile }: { profile: Profile }) {
  const { t, tp } = useI18n();
  const { device, noise, locale } = profile;
  const screen = device.screens[0];
  const languages = locale.languages === "auto" ? t("value.auto") : locale.languages.join(", ");
  return (
    <div className="flex flex-col">
      <Row label={t("preview.system")} value={`${t(`os.${device.os.name}`)} ${device.os.version} · ${t("preview.build", { build: device.os.build })}`} />
      <Row label={t("preview.cpu")} value={`${tp("preview.cores", device.cpu.cores)} · ${t("preview.gb", { count: device.memory_gb })}`} />
      <Row label={t("preview.gpu")} value={gpuName(device.gpu.set)} />
      {screen && <Row label={t("preview.screen")} value={`${screen.width} × ${screen.height} · ${screen.dpr}x · ${screen.refresh_hz} Hz`} />}
      <Row label={t("group.place")} value={`${languages} · ${locale.timezone === "auto" ? t("value.auto") : locale.timezone}`} />
      <Row label={t("preview.seed")} value={shortSeed(noise.seed)} />
    </div>
  );
}

/** The profile's details, what sites will see, the validator's verdict, and a new fingerprint that keeps the fixed
 * fields. */
export function OverviewTab({ editor }: { editor: Editor }) {
  const { t, tp } = useI18n();
  const { draft, report } = editor;
  if (!draft) return null;
  const locks = draft.locks ?? [];
  return (
    <div className="flex flex-col gap-4">
      <MetaCard editor={editor} />
      <ContinuityCard report={editor.info?.continuity} />
      <section className="flex flex-col gap-3 rounded-[14px] border border-white/[0.07] bg-surface-2/50 p-4">
        <header className="flex flex-wrap items-center gap-2">
          {report && <Chip tone={scoreTone(report)}>{t("preview.score", { score: report.score })}</Chip>}
          <span className="text-[12px] text-text-3">{locks.length ? tp("editor.fixed", locks.length) : t("editor.all_auto")}</span>
          <Button data-testid="editor-regenerate" size="sm" variant="secondary" className="ml-auto h-8" disabled={editor.running || editor.busy !== null} onClick={() => void editor.regenerate()}>
            <RefreshCw className={cn(editor.busy === "regenerating" && "animate-spin-slow")} />
            {t("editor.regenerate")}
          </Button>
        </header>
        <div data-testid="editor-summary"><Summary profile={draft} /></div>
        {report && report.findings.length > 0 && (
          <div className="flex flex-col gap-1.5 border-t border-white/[0.06] pt-3"><FindingLines findings={report.findings} /></div>
        )}
      </section>
      <p className="text-[12px] text-text-3">{editor.running ? t("editor.running_note") : t("editor.regenerate_note")}</p>
    </div>
  );
}
