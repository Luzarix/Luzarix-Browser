import { AppWindow, Compass, Cpu, Gauge, Laptop, MemoryStick, Monitor, RefreshCw, Type } from "lucide-react";
import { useI18n } from "@/i18n/i18n";
import type { DeviceModel } from "@/shared/api/types";
import { cn } from "@/shared/lib/cn";
import { ErrorLine } from "@/shared/ui/error-line";
import { Button } from "@/shared/ui/button";
import { FindingLines } from "../editor/fingerprint-tab";
import { isLocked } from "../editor/paths";
import { Fact } from "../fact";
import { LockButton } from "../lock-button";
import { ScoreHead } from "../score";
import { gpuName } from "./describe";
import { FIXABLE } from "./making";
import type { MakingEditor } from "./use-making";

function Rows({ device, profile }: { device: DeviceModel; profile: MakingEditor }) {
  const { t, tp } = useI18n();
  const lock = (path: string) => (
    <LockButton locked={isLocked(profile.draft.locks, path)} disabled={profile.busy !== null} onToggle={() => profile.toggleLock(path)} />
  );
  const screen = device.screens[0];
  const laptop = device.battery !== "none" || screen?.internal;
  const browser = device.browser.version === "engine" ? t("preview.engine_version") : device.browser.version;
  return (
    <div className="flex flex-col divide-y divide-white/[0.06]">
      <Fact icon={AppWindow} label={t("preview.system")} value={`${t(`os.${device.os.name}`)} ${device.os.version} · ${t("preview.build", { build: device.os.build })} · ${device.os.arch}`} />
      <Fact icon={Compass} label={t("preview.browser")} value={`Chrome · ${browser}`} />
      <Fact icon={Cpu} label={t("preview.cpu")} value={tp("preview.cores", device.cpu.cores)} aside={lock(FIXABLE.cpu)} />
      <Fact icon={MemoryStick} label={t("preview.memory")} value={t("preview.gb", { count: device.memory_gb })} aside={lock(FIXABLE.memory)} />
      <Fact icon={Gauge} label={t("preview.gpu")} value={gpuName(device.gpu.set)} aside={lock(FIXABLE.gpu)} />
      {screen && <Fact icon={Monitor} label={t("preview.screen")} value={`${screen.width} × ${screen.height} · ${screen.dpr}x · ${screen.refresh_hz} Hz`} aside={lock(FIXABLE.screen)} />}
      <Fact icon={Laptop} label={t("preview.kind")} value={laptop ? t("preview.laptop") : t("preview.desktop")} />
      <Fact icon={Type} label={t("preview.fonts")} value={`${device.fonts.set} · ${device.voices.set}`} />
    </div>
  );
}

function Body({ profile }: { profile: MakingEditor }) {
  const { t } = useI18n();
  const { draft, report, error } = profile;
  if (error) {
    return (
      <div className="flex flex-col gap-1 text-[13px]">
        <ErrorLine error={error} lead={t("preview.failed")} className="text-[13px]" />
        <p className="cursor-text text-[12px] text-text-3 select-text">{error.message}</p>
      </div>
    );
  }
  if (!draft.device) return <div className="flex animate-pulse-soft flex-col gap-2.5">{Array.from({ length: 8 }, (_, index) => <span key={index} className="h-8 rounded-[10px] bg-white/[0.06]" />)}</div>;
  return (
    <>
      <Rows device={draft.device} profile={profile} />
      {report && report.findings.length > 0 && <div className="flex flex-col gap-1.5 border-t border-white/[0.09] pt-3"><FindingLines findings={report.findings} /></div>}
    </>
  );
}

/** The fingerprint a new profile gets, beside every tab: what sites will see, the validator's verdict, and a way to
 * get another one. */
export function FingerprintPreview({ profile }: { profile: MakingEditor }) {
  const { t } = useI18n();
  const { report, busy, draft } = profile;
  const loading = busy !== null;
  return (
    <section data-testid="fingerprint-preview" className="lx-lit mb-5 flex min-h-0 flex-col overflow-hidden rounded-[18px]">
      <header className="shrink-0 px-4 pt-3.5 pb-2"><ScoreHead title={t("preview.title")} report={draft.device ? report : null} locks={draft.locks.length} /></header>
      <div className="flex min-h-0 flex-1 flex-col gap-3 overflow-y-auto px-4 pb-4">
        <Body profile={profile} />
        <p className="border-t border-white/[0.09] pt-3 text-[12px] leading-relaxed text-text-3">{t("preview.unique")} {t("preview.lock_note")}</p>
      </div>
      <footer className="flex shrink-0 flex-col border-t border-white/[0.09] bg-ink/25 p-3">
        <Button data-testid="preview-regenerate" variant="secondary" disabled={loading} onClick={() => void profile.regenerate()}>
          <RefreshCw className={cn(loading && "animate-spin-slow")} />
          {t("preview.regenerate")}
        </Button>
      </footer>
    </section>
  );
}
