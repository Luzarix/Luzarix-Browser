import { AppWindow, Cpu, Gauge, Hash, Languages, Monitor, RefreshCw } from "lucide-react";
import { useI18n } from "@/i18n/i18n";
import type { Profile } from "@/shared/api/types";
import { cn } from "@/shared/lib/cn";
import { Button } from "@/shared/ui/button";
import { gpuName, shortSeed } from "../create/describe";
import { Fact } from "../fact";
import { ScoreHead } from "../score";
import { ContinuityCard } from "./continuity-card";
import { FindingLines } from "./fingerprint-tab";
import type { Folder } from "../folders/list";
import { MetaCard } from "./meta-card";
import type { Editor } from "./use-editor";

function Summary({ profile }: { profile: Profile }) {
  const { t, tp } = useI18n();
  const { device, noise, locale } = profile;
  const screen = device.screens[0];
  const languages = locale.languages === "auto" ? t("value.auto") : locale.languages.join(", ");
  return (
    <div className="grid grid-cols-2 gap-x-6 gap-y-1">
      <Fact icon={AppWindow} label={t("preview.system")} value={`${t(`os.${device.os.name}`)} ${device.os.version} · ${t("preview.build", { build: device.os.build })}`} />
      <Fact icon={Cpu} label={t("preview.cpu")} value={`${tp("preview.cores", device.cpu.cores)} · ${t("preview.gb", { count: device.memory_gb })}`} />
      <Fact icon={Gauge} label={t("preview.gpu")} value={gpuName(device.gpu.set)} />
      {screen && <Fact icon={Monitor} label={t("preview.screen")} value={`${screen.width} × ${screen.height} · ${screen.dpr}x · ${screen.refresh_hz} Hz`} />}
      <Fact icon={Languages} label={t("group.place")} value={`${languages} · ${locale.timezone === "auto" ? t("value.auto") : locale.timezone}`} />
      <Fact icon={Hash} label={t("preview.seed")} value={shortSeed(noise.seed)} />
    </div>
  );
}

/** The profile's details, what sites will see, the validator's verdict, and a new fingerprint that keeps the fixed
 * fields. */
export function OverviewTab({ editor, folders }: { editor: Editor; folders: Folder[] }) {
  const { t } = useI18n();
  const { draft, report } = editor;
  if (!draft) return null;
  const locks = draft.locks ?? [];
  return (
    <div className="flex flex-col gap-4">
      <MetaCard editor={editor} folders={folders} />
      <ContinuityCard report={editor.info?.continuity} />
      <section className="lx-group flex flex-col gap-4 p-4">
        <header className="flex items-center gap-3">
          <ScoreHead title={t("preview.title")} report={report} locks={locks.length} />
          <Button data-testid="editor-regenerate" size="sm" variant="secondary" className="ml-auto" disabled={editor.running || editor.busy !== null} onClick={() => void editor.regenerate()}>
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
