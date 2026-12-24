import * as React from "react";
import { AppWindow, Cable, Cpu, Monitor, Play, Plug, RefreshCw, Server, Unplug } from "lucide-react";
import { useI18n } from "@/i18n/i18n";
import type { ServiceView } from "@/shared/api/types";
import { cn } from "@/shared/lib/cn";
import { errorText } from "@/shared/lib/error-text";
import { dateTime } from "@/shared/lib/format";
import { Button } from "@/shared/ui/button";
import { Card } from "@/shared/ui/card";
import { CopyText } from "@/shared/ui/copy-text";
import { EmptyState } from "@/shared/ui/empty-state";
import { IconPlate, type Hue } from "@/shared/ui/icon-plate";
import { PageHeader } from "@/shared/ui/page-header";
import { useService } from "./use-service";

/** A figure worth seeing from afar, lit in its hue. */
function Figure({ icon: Icon, hue, label, value, alive }: { icon: React.ComponentType; hue: Hue; label: string; value: string; alive?: boolean }) {
  return (
    <section data-hue={hue} className="lx-lit flex min-w-0 items-center gap-3.5 rounded-[18px] p-4 shadow-e2">
      <IconPlate size="md" className="size-11 rounded-[13px]"><Icon /></IconPlate>
      <div className="flex min-w-0 flex-col gap-1.5">
        <span className={cn("truncate text-[21px] leading-none font-semibold tracking-[-0.025em] tabular-nums", alive && "text-success")}>{value}</span>
        <span className="truncate text-[12px] leading-none text-text-2">{label}</span>
      </div>
    </section>
  );
}

function Figures({ view }: { view: ServiceView }) {
  const { t } = useI18n();
  const { status, hello } = view;
  return (
    <div className="grid grid-cols-2 gap-3 min-[900px]:grid-cols-4">
      <Figure icon={AppWindow} hue="brand" label={t("service.profiles")} value={String(status.profiles)} />
      <Figure icon={Play} hue="success" label={t("service.running")} value={String(status.running)} alive={status.running > 0} />
      <Figure icon={Server} hue="violet" label={t("service.version")} value={hello.service} />
      <Figure icon={Plug} hue="cyan" label={t("service.api")} value={`lba/${hello.version}`} />
    </div>
  );
}

/** One fact of a card: its name at the left, the fact at the right. */
function Fact({ label, children }: { label: string; children: React.ReactNode }) {
  return (
    <div className="flex min-h-10 items-center justify-between gap-4 py-2">
      <dt className="shrink-0 text-[13px] text-text-2">{label}</dt>
      <dd className="min-w-0 truncate text-[13px] font-medium">{children}</dd>
    </div>
  );
}

const FACTS = "-my-2 flex flex-col divide-y divide-white/[0.07]";

function Details({ view }: { view: ServiceView }) {
  const { t, language } = useI18n();
  const { status } = view;
  const nothing = (text: string) => <p className="text-[13px] leading-relaxed text-text-2">{text}</p>;
  return (
    <div className="grid grid-cols-1 items-start gap-3 min-[900px]:grid-cols-2">
      <Card icon={Monitor} title={t("settings.computer")} className="min-[900px]:row-span-2">
        <dl className={FACTS}>
          <Fact label={t("service.computer")}>{`${t(`os.${status.os}`)} · ${status.arch}`}</Fact>
          <Fact label={t("service.manager")}>{view.client}</Fact>
          <Fact label={t("service.remote")}>{status.remote_access ? t("service.remote_on") : t("service.remote_off")}</Fact>
        </dl>
        <div className="flex flex-col gap-1.5">
          <span className="text-[13px] text-text-2">{t("service.data_dir")}</span>
          <CopyText text={status.data_dir} />
        </div>
      </Card>
      <Card icon={Cpu} title={t("service.engines")}>
        {status.engines.length > 0
          ? <div className="flex flex-wrap gap-2">{status.engines.map((engine) => <span key={engine} className="lx-well flex h-8 items-center rounded-[10px] px-3 font-mono text-[12.5px]">{engine}</span>)}</div>
          : nothing(t("service.engines_none"))}
      </Card>
      <Card icon={Cable} title={t("service.clients")}>
        {status.clients.length > 0
          ? <dl className={FACTS}>{status.clients.map((client) => <Fact key={`${client.name}${client.since}`} label={client.name}>{t("service.since", { time: dateTime(client.since, language) })}</Fact>)}</dl>
          : nothing("—")}
      </Card>
    </div>
  );
}

/** What the service is and how it runs: versions, data folder, engines, connected programs. */
export function ServicePage() {
  const { t } = useI18n();
  const { view, error, reload } = useService();
  if (!view) {
    const retry = <Button variant="secondary" onClick={() => void reload()}><RefreshCw />{t("service.retry")}</Button>;
    const text = error ? `${t("service.offline_text")} ${errorText(t, error)}` : t("link.connecting");
    return <EmptyState icon={Unplug} hue="warning" title={t("service.offline_title")} text={text} action={retry} />;
  }
  const refresh = <Button variant="secondary" onClick={() => void reload()}><RefreshCw />{t("service.refresh")}</Button>;
  return (
    <div className="flex h-full flex-col">
      <PageHeader icon={Server} title={t("service.title")} actions={refresh}>
        <p className="text-[13px] text-text-2">{t("service.lead")}</p>
      </PageHeader>
      <div className="flex min-h-0 flex-1 flex-col gap-3 overflow-y-auto px-5 pt-1 pb-6">
        <Figures view={view} />
        <Details view={view} />
      </div>
    </div>
  );
}
