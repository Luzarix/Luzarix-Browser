import type * as React from "react";
import { RefreshCw, ShieldCheck } from "lucide-react";
import { useI18n } from "@/i18n/i18n";
import type { DeviceModel, ValidationReport } from "@/shared/api/types";
import { cn } from "@/shared/lib/cn";
import { errorText } from "@/shared/lib/error-text";
import { Button } from "@/shared/ui/button";
import { Chip, type ChipTone } from "@/shared/ui/chip";
import { LockButton } from "../lock-button";
import { FindingLines } from "../editor/fingerprint-tab";
import { isLocked } from "../editor/paths";
import { gpuName } from "./describe";
import { FIXABLE } from "./making";
import type { MakingEditor } from "./use-making";

function scoreTone({ score, findings }: ValidationReport): ChipTone {
  if (findings.some((finding) => finding.level === "error")) return "danger";
  return score >= 90 ? "success" : "warning";
}

function Row({ label, value, lock }: { label: string; value: string; lock?: React.ReactNode }) {
  return (
    <div className="grid min-h-7 grid-cols-[104px_1fr_auto] items-center gap-2 text-[13px]">
      <span className="text-text-3">{label}</span>
      <span className="min-w-0 break-words" title={value}>{value}</span>
      {lock}
    </div>
  );
}

function Rows({ device, profile }: { device: DeviceModel; profile: MakingEditor }) {
  const { t, tp } = useI18n();
  const lock = (path: string) => (
    <LockButton locked={isLocked(profile.draft.locks, path)} disabled={profile.busy !== null} onToggle={() => profile.toggleLock(path)} />
  );
  const screen = device.screens[0];
  const laptop = device.battery !== "none" || screen?.internal;
  const browser = device.browser.version === "engine" ? t("preview.engine_version") : device.browser.version;
  return (
    <div className="flex flex-col">
      <Row label={t("preview.system")} value={`${t(`os.${device.os.name}`)} ${device.os.version} · ${t("preview.build", { build: device.os.build })} · ${device.os.arch}`} />
      <Row label={t("preview.browser")} value={`Chrome · ${browser}`} />
      <Row label={t("preview.cpu")} value={tp("preview.cores", device.cpu.cores)} lock={lock(FIXABLE.cpu)} />
      <Row label={t("preview.memory")} value={t("preview.gb", { count: device.memory_gb })} lock={lock(FIXABLE.memory)} />
      <Row label={t("preview.gpu")} value={gpuName(device.gpu.set)} lock={lock(FIXABLE.gpu)} />
      {screen && <Row label={t("preview.screen")} value={`${screen.width} × ${screen.height} · ${screen.dpr}x · ${screen.refresh_hz} Hz`} lock={lock(FIXABLE.screen)} />}
      <Row label={t("preview.kind")} value={laptop ? t("preview.laptop") : t("preview.desktop")} />
      <Row label={t("preview.fonts")} value={`${device.fonts.set} · ${device.voices.set}`} />
    </div>
  );
}

function Body({ profile }: { profile: MakingEditor }) {
  const { t } = useI18n();
  const { draft, report, error } = profile;
  if (error) {
    return (
      <div className="flex flex-col gap-1 text-[13px]">
        <p className="text-warning">{t("preview.failed")} {errorText(t, error)}</p>
        <p className="text-[12px] text-text-3">{error.message}</p>
      </div>
    );
  }
  if (!draft.device) return <div className="flex flex-col gap-2">{Array.from({ length: 7 }, (_, index) => <span key={index} className="lx-skeleton h-4 rounded" />)}</div>;
  return (
    <>
      <Rows device={draft.device} profile={profile} />
      {report && report.findings.length > 0 && <div className="flex flex-col gap-1.5 border-t border-white/[0.1] pt-3"><FindingLines findings={report.findings} /></div>}
    </>
  );
}

/** The fingerprint a new profile gets, beside every tab: what sites will see, the validator's verdict, and a way to
 * get another one. */
export function FingerprintPreview({ profile }: { profile: MakingEditor }) {
  const { t, tp } = useI18n();
  const { report, busy, draft } = profile;
  const loading = busy !== null;
  return (
    <section data-testid="fingerprint-preview" className="flex min-h-0 flex-col gap-3 overflow-y-auto rounded-[16px] border border-brand-300/25 bg-[linear-gradient(180deg,rgba(91,140,255,.16),rgba(123,92,255,.08))] p-4">
      <header className="flex items-center gap-2">
        <ShieldCheck className="size-4 shrink-0 text-brand-300" />
        <h3 className="text-[14px] font-semibold">{t("preview.title")}</h3>
        <Button data-testid="preview-regenerate" size="sm" variant="secondary" className="ml-auto h-7 px-3 text-[12px]" disabled={loading} onClick={() => void profile.regenerate()}>
          <RefreshCw className={cn(loading && "animate-spin-slow")} />
          {t("preview.regenerate")}
        </Button>
      </header>
      <div className="flex flex-wrap items-center gap-1.5">
        {report && draft.device && <Chip tone={scoreTone(report)}>{t("preview.score", { score: report.score })}</Chip>}
        {draft.locks.length > 0 && <Chip tone="brand">{tp("editor.fixed", draft.locks.length)}</Chip>}
      </div>
      <Body profile={profile} />
      <p className="mt-auto border-t border-white/[0.1] pt-3 text-[12px] text-text-3">{t("preview.unique")} {t("preview.lock_note")}</p>
    </section>
  );
}
