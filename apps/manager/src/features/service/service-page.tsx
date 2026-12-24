import * as React from "react";
import { AppWindow, Cable, Cpu, FolderOpen, LayoutDashboard, Monitor, Network, Play, Plug, RefreshCw, Server, Unplug } from "lucide-react";
import { useI18n } from "@/i18n/i18n";
import type { ServiceView } from "@/shared/api/types";
import { cn } from "@/shared/lib/cn";
import { errorText } from "@/shared/lib/error-text";
import { dateTime } from "@/shared/lib/format";
import { Button } from "@/shared/ui/button";
import { CardTitle } from "@/shared/ui/card-title";
import { Chip } from "@/shared/ui/chip";
import { CopyText } from "@/shared/ui/copy-text";
import { EmptyState } from "@/shared/ui/empty-state";
import { PageHeader } from "@/shared/ui/page-header";
import { useService } from "./use-service";

function Card({ icon, title, children, wide }: { icon: React.ComponentType<{ className?: string }>; title: string; children: React.ReactNode; wide?: boolean }) {
  return (
    <section className={cn("lx-surface lx-lift flex min-w-0 flex-col gap-3 rounded-[16px] p-4", wide && "col-span-2")}>
      <CardTitle icon={icon}>{title}</CardTitle>
      <div className="text-[15px] font-medium">{children}</div>
    </section>
  );
}

/** A count worth seeing from afar. */
function Count({ value, alive }: { value: number; alive?: boolean }) {
  return <span className={cn("text-[26px] leading-none font-semibold tabular-nums", alive && "text-success drop-shadow-[0_0_12px_rgba(46,216,167,.6)]")}>{value}</span>;
}

function Cards({ view }: { view: ServiceView }) {
  const { t, language } = useI18n();
  const { status } = view;
  const list = (items: string[], empty: string) =>
    items.length > 0 ? <div className="flex flex-wrap gap-1.5">{items.map((item) => <Chip key={item}>{item}</Chip>)}</div> : <p className="text-[13px] text-text-2">{empty}</p>;
  return (
    <div className="grid grid-cols-2 gap-3 xl:grid-cols-4">
      <Card icon={AppWindow} title={t("service.profiles")}><Count value={status.profiles} /></Card>
      <Card icon={Play} title={t("service.running")}><Count value={status.running} alive={status.running > 0} /></Card>
      <Card icon={Server} title={t("service.version")}>{view.hello.service}</Card>
      <Card icon={Plug} title={t("service.api")}>lba/{view.hello.version}</Card>
      <Card icon={Monitor} title={t("service.computer")}>{`${t(`os.${status.os}`)} · ${status.arch}`}</Card>
      <Card icon={LayoutDashboard} title={t("service.manager")}>{view.client}</Card>
      <Card icon={Network} title={t("service.remote")} wide>{status.remote_access ? t("service.remote_on") : t("service.remote_off")}</Card>
      <Card icon={FolderOpen} title={t("service.data_dir")} wide><CopyText text={status.data_dir} /></Card>
      <Card icon={Cpu} title={t("service.engines")} wide>{list(status.engines, t("service.engines_none"))}</Card>
      <Card icon={Cable} title={t("service.clients")} wide>
        {list(status.clients.map((client) => `${client.name} · ${t("service.since", { time: dateTime(client.since, language) })}`), "—")}
      </Card>
    </div>
  );
}

/** What the service is and how it runs: versions, data folder, engines, connected programs. */
export function ServicePage() {
  const { t } = useI18n();
  const { view, error, reload } = useService();
  if (!view) {
    const retry = <Button size="sm" variant="secondary" onClick={() => void reload()}>{t("service.retry")}</Button>;
    const text = error ? `${t("service.offline_text")} ${errorText(t, error)}` : t("link.connecting");
    return <EmptyState icon={Unplug} title={t("service.offline_title")} text={text} action={retry} />;
  }
  const refresh = <Button size="sm" variant="secondary" className="h-9" onClick={() => void reload()}><RefreshCw />{t("service.refresh")}</Button>;
  return (
    <div className="flex h-full flex-col">
      <PageHeader icon={Server} title={t("service.title")} actions={refresh}>
        <p className="text-[13px] text-text-2">{t("service.lead")}</p>
      </PageHeader>
      <div className="min-h-0 flex-1 overflow-y-auto px-5 pt-1 pb-8"><Cards view={view} /></div>
    </div>
  );
}
