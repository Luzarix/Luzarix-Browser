import * as React from "react";
import { Copy, RefreshCw, Unplug } from "lucide-react";
import { useI18n } from "@/i18n/i18n";
import type { ServiceView } from "@/shared/api/types";
import { errorText } from "@/shared/lib/error-text";
import { dateTime } from "@/shared/lib/format";
import { Button } from "@/shared/ui/button";
import { Chip } from "@/shared/ui/chip";
import { EmptyState } from "@/shared/ui/empty-state";
import { useToast } from "@/shared/ui/toaster";
import { useService } from "./use-service";

function Card({ title, children, wide }: { title: string; children: React.ReactNode; wide?: boolean }) {
  return (
    <section className={`lx-surface flex flex-col gap-2 rounded-[14px] p-4 ${wide ? "col-span-2" : ""}`}>
      <h2 className="text-[11px] font-semibold tracking-wider text-text-3 uppercase">{title}</h2>
      <div className="text-[14px]">{children}</div>
    </section>
  );
}

function DataFolder({ path }: { path: string }) {
  const { t } = useI18n();
  const toast = useToast();
  const copy = async () => {
    await navigator.clipboard.writeText(path);
    toast(t("service.copied"));
  };
  return (
    <div className="flex items-center gap-2">
      <code className="min-w-0 flex-1 truncate font-mono text-[13px] text-text-2 select-text">{path}</code>
      <Button variant="ghost" size="icon-sm" aria-label={t("service.copy")} title={t("service.copy")} onClick={() => void copy()}>
        <Copy />
      </Button>
    </div>
  );
}

function Cards({ view }: { view: ServiceView }) {
  const { t, language } = useI18n();
  const { status } = view;
  const list = (items: string[], empty: string) =>
    items.length > 0 ? <div className="flex flex-wrap gap-1.5">{items.map((item) => <Chip key={item}>{item}</Chip>)}</div> : <p className="text-[13px] text-text-2">{empty}</p>;
  return (
    <div className="grid grid-cols-2 gap-3 xl:grid-cols-4">
      <Card title={t("service.version")}>{view.hello.service}</Card>
      <Card title={t("service.api")}>lba/{view.hello.version}</Card>
      <Card title={t("service.profiles")}>{status.profiles}</Card>
      <Card title={t("service.running")}>{status.running}</Card>
      <Card title={t("service.computer")}>{`${t(`os.${status.os}`)} · ${status.arch}`}</Card>
      <Card title={t("service.manager")}>{view.client}</Card>
      <Card title={t("service.remote")}>{status.remote_access ? t("service.remote_on") : t("service.remote_off")}</Card>
      <Card title={t("service.data_dir")} wide><DataFolder path={status.data_dir} /></Card>
      <Card title={t("service.engines")} wide>{list(status.engines, t("service.engines_none"))}</Card>
      <Card title={t("service.clients")} wide>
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
  return (
    <div className="h-full overflow-y-auto px-6 pt-5 pb-8">
      <div className="mb-5 flex items-start gap-4">
        <div className="flex-1">
          <h1 className="text-[19px] font-semibold tracking-tight">{t("service.title")}</h1>
          <p className="mt-1 text-[13px] text-text-2">{t("service.lead")}</p>
        </div>
        <Button size="sm" variant="secondary" onClick={() => void reload()}>
          <RefreshCw />
          {t("service.refresh")}
        </Button>
      </div>
      <Cards view={view} />
    </div>
  );
}
