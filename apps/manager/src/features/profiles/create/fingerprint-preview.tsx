import type * as React from "react";
import { CircleAlert, Info, RefreshCw, ShieldCheck, TriangleAlert } from "lucide-react";
import { useI18n } from "@/i18n/i18n";
import type { Finding, GeneratedFingerprint } from "@/shared/api/types";
import { cn } from "@/shared/lib/cn";
import { errorText } from "@/shared/lib/error-text";
import { Button } from "@/shared/ui/button";
import { Chip, type ChipTone } from "@/shared/ui/chip";
import { LockButton } from "../lock-button";
import { gpuName } from "./describe";
import { FIXABLE } from "./fixed";
import type { Preview } from "./use-preview";

function scoreTone(fingerprint: GeneratedFingerprint): ChipTone {
  const { score, findings } = fingerprint.report;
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

function Rows({ fingerprint, preview }: { fingerprint: GeneratedFingerprint; preview: Preview }) {
  const { t, tp } = useI18n();
  const { device } = fingerprint;
  const lock = (path: string) => (
    <LockButton locked={preview.locks.includes(path)} disabled={preview.loading} onToggle={() => preview.toggleLock(path)} />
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

const LEVEL_ICON = { error: CircleAlert, warning: TriangleAlert, info: Info } as const;

function Findings({ findings }: { findings: Finding[] }) {
  const { t } = useI18n();
  if (findings.length === 0) return null;
  return (
    <ul className="flex flex-col gap-1.5 border-t border-white/[0.06] pt-3">
      {findings.map((finding, index) => {
        const Icon = LEVEL_ICON[finding.level];
        return (
          <li key={index} className={cn("flex gap-2 text-[12px]", finding.level === "error" ? "text-danger" : finding.level === "warning" ? "text-warning" : "text-text-2")}>
            <Icon className="mt-px size-3.5 shrink-0" />
            <span>{t(finding.message_key, finding.args)}</span>
          </li>
        );
      })}
    </ul>
  );
}

function Body({ preview }: { preview: Preview }) {
  const { t } = useI18n();
  if (preview.result) return <><Rows fingerprint={preview.result} preview={preview} /><Findings findings={preview.result.report.findings} /></>;
  if (preview.error) {
    return (
      <div className="flex flex-col gap-1 text-[13px]">
        <p className="text-warning">{t("preview.failed")} {errorText(t, preview.error)}</p>
        <p className="text-[12px] text-text-3">{preview.error.message}</p>
      </div>
    );
  }
  return <div className="flex flex-col gap-2">{Array.from({ length: 7 }, (_, index) => <span key={index} className="lx-skeleton h-4 rounded" />)}</div>;
}

/** The model a new profile gets: what sites will see, the validator's verdict, and a way to get another one. */
export function FingerprintPreview({ preview }: { preview: Preview }) {
  const { t } = useI18n();
  const result = preview.result;
  return (
    <section data-testid="fingerprint-preview" className="flex flex-col gap-3 rounded-[14px] border border-white/[0.07] bg-surface-2/50 p-4">
      <header className="flex flex-wrap items-center gap-2">
        <ShieldCheck className="size-4 text-brand-300" />
        <h3 className="text-[14px] font-semibold">{t("preview.title")}</h3>
        <Button size="sm" variant="ghost" className="ml-auto h-7" disabled={preview.loading} onClick={preview.regenerate}>
          <RefreshCw className={cn(preview.loading && "animate-spin-slow")} />
          {t("preview.regenerate")}
        </Button>
        {result && <Chip tone={scoreTone(result)} className="w-fit basis-full">{t("preview.score", { score: result.report.score })}</Chip>}
      </header>
      <Body preview={preview} />
      <p className="border-t border-white/[0.06] pt-3 text-[12px] text-text-3">{t("preview.unique")} {t("preview.lock_note")}</p>
    </section>
  );
}
