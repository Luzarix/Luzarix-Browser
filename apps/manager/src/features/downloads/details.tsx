import * as React from "react";
import { Compass, Download, RefreshCw, X } from "lucide-react";
import { useI18n } from "@/i18n/i18n";
import type { ProgramView } from "@/shared/api/program";
import { installError, installPercent, isUnderWay } from "@/shared/lib/engine-view";
import { percent, stageText } from "@/shared/lib/program-update";
import { speedOf } from "@/shared/lib/rate";
import { useEngineInstall } from "@/shared/lib/use-engine-install";
import { Button } from "@/shared/ui/button";
import { ErrorLine } from "@/shared/ui/error-line";
import { IconPlate, type Hue } from "@/shared/ui/icon-plate";
import { ProgramActions } from "@/shared/ui/program-actions";
import { Progress } from "@/shared/ui/progress";
import { megabytes, minutesLeft } from "./standing";

function Section({ icon: Icon, hue, title, children }: { icon: React.ComponentType; hue: Hue; title: string; children: React.ReactNode }) {
  return (
    <section data-hue={hue} className="flex gap-3 p-4">
      <IconPlate><Icon /></IconPlate>
      <div className="flex min-w-0 flex-1 flex-col gap-2 text-[12.5px] text-text-2">
        <h3 className="flex min-h-7 items-center text-[13.5px] font-semibold text-foreground">{title}</h3>
        {children}
      </div>
    </section>
  );
}

/** "86 of 210 MB · 5.2 MB/s · about 2 minutes left", as far as it is known. */
function Amount() {
  const { t, tp, language } = useI18n();
  const { state, samples } = useEngineInstall();
  if (!state) return null;
  const amount = { done: state.done_bytes, total: state.total_bytes };
  const speed = speedOf(samples);
  const minutes = minutesLeft(amount, speed);
  const parts = [
    amount.total ? t("downloads.amount", { done: megabytes(amount.done, language), total: megabytes(amount.total, language) }) : null,
    speed ? t("downloads.speed", { speed: megabytes(speed, language) }) : null,
    minutes === null ? null : minutes === 0 ? t("downloads.left_moment") : tp("downloads.left", minutes),
  ];
  return <p data-testid="downloads-amount" className="tabular-nums">{parts.filter(Boolean).join(" · ")}</p>;
}

/** The engine: what it is at, and what can be done about it. */
function EngineSection({ engines }: { engines: string[] }) {
  const { t } = useI18n();
  const { state, install, cancel } = useEngineInstall();
  if (!state) return engines[0] ? <Section icon={Compass} hue="brand" title={t("downloads.engine")}><p>{t("downloads.installed", { version: engines[0] })}</p></Section> : null;
  const error = installError(state);
  const again = <Button size="sm" data-testid="downloads-install" onClick={install}>{error ? <RefreshCw /> : <Download />}{t(error ? "downloads.try_again" : "downloads.download")}</Button>;
  return (
    <Section icon={Compass} hue={error ? "danger" : "brand"} title={t("downloads.engine")}>
      {isUnderWay(state) ? (
        <>
          <p>{t(`downloads.step_${state.stage}`, { version: state.version ?? "" })}</p>
          <Progress key={state.stage} percent={installPercent(state)} />
          {state.stage === "downloading" && <Amount />}
          {state.missing && <p className="text-text-3">{t("downloads.waiting")}</p>}
          {state.stage === "downloading" && <div><Button size="sm" variant="secondary" data-testid="downloads-cancel" onClick={cancel}><X />{t("downloads.cancel")}</Button></div>}
        </>
      ) : error ? (
        <>
          <ErrorLine error={error} className="text-[12.5px] text-danger" />
          <p className="cursor-text break-words text-text-3 select-text">{error.message}</p>
          <div>{again}</div>
        </>
      ) : engines.length === 0 && state.missing ? (
        <><p>{t("downloads.missing_text")}</p><div>{again}</div></>
      ) : <p>{t("downloads.installed", { version: engines[0] ?? state.version ?? "" })}</p>}
    </Section>
  );
}

function ProgramSection({ view }: { view: ProgramView }) {
  const { t } = useI18n();
  const { update, version } = view;
  return (
    <Section icon={Download} hue="violet" title={t("downloads.program")}>
      <p>{stageText(t, update, version)}</p>
      {update.stage === "downloading" && <Progress percent={percent(update)} />}
      <div><ProgramActions update={update} /></div>
    </Section>
  );
}

/** What opens under the pill: the engine and the program, each with its state and its buttons. */
export function Details({ engines, program }: { engines: string[]; program: ProgramView | null }) {
  return (
    <div data-testid="downloads-details" className="flex flex-col divide-y divide-white/[0.08]">
      <EngineSection engines={engines} />
      {program && program.update.stage !== "off" && <ProgramSection view={program} />}
    </div>
  );
}
