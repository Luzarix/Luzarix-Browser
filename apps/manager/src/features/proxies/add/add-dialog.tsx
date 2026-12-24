import * as React from "react";
import { Globe, ListPlus, LoaderCircle, SquarePen } from "lucide-react";
import { useI18n } from "@/i18n/i18n";
import type { ProxyInfo } from "@/shared/api/types";
import { Button } from "@/shared/ui/button";
import { Dialog } from "@/shared/ui/dialog";
import { Segmented } from "@/shared/ui/segmented";
import { useToast } from "@/shared/ui/toaster";
import { BulkForm } from "./bulk-form";
import { SingleForm } from "./single-form";
import { useBulk, type Bulk } from "./use-bulk";
import { useSingle, type Single } from "./use-single";

type Mode = "single" | "bulk";

interface AddDialogProps {
  open: boolean;
  /** The proxies in the list, to tell a repeated one. */
  proxies: ProxyInfo[];
  /** The service asked for the exit IP, shared with the page. */
  service: string;
  onService: (service: string) => void;
  onClose: () => void;
  /** New proxies are in the list; `checks`: they are to be checked now. */
  onAdded: (ids: string[], checks: boolean) => void;
}

function Footer({ mode, single, bulk, onClose, onSubmit }: { mode: Mode; single: Single; bulk: Bulk; onClose: () => void; onSubmit: () => void }) {
  const { t } = useI18n();
  if (mode === "bulk" && bulk.result) return <Button data-testid="proxies-done" onClick={onClose}>{t("proxies.done")}</Button>;
  const busy = mode === "single" ? single.busy : bulk.busy;
  const ready = mode === "single" ? single.url !== null && !single.listed : bulk.text.trim() !== "";
  const count = mode === "bulk" ? bulk.lines.urls.length : 0;
  return (
    <>
      <Button variant="ghost" onClick={onClose}>{t("confirm.cancel")}</Button>
      <Button data-testid="proxies-import" disabled={busy || !ready} onClick={onSubmit}>
        {busy && <LoaderCircle className="animate-spin-slow" />}
        {count > 0 ? t("proxies.add_count", { count }) : t("proxies.add_submit")}
      </Button>
    </>
  );
}

/** Adds proxies: one by hand, checked first if wanted, or a whole list at once. */
export function AddDialog({ open, proxies, service, onService, onClose, onAdded }: AddDialogProps) {
  const { t, tp } = useI18n();
  const toast = useToast();
  const [mode, setMode] = React.useState<Mode>("single");
  const single = useSingle(proxies, service);
  const bulk = useBulk();
  const close = () => {
    single.clear();
    bulk.clear();
    onClose();
  };
  const finish = (count: number) => {
    toast(tp("proxies.added", count));
    close();
  };
  const addOne = async () => {
    const id = await single.add();
    if (id === null) return;
    onAdded([id], true);
    finish(1);
  };
  const addMany = async () => {
    const result = await bulk.add();
    if (!result) return;
    if (result.added.length > 0) onAdded(result.added.map((proxy) => proxy.id), bulk.checks);
    // With lines left out the report stays to be read.
    if (result.skipped.length === 0) finish(result.added.length);
  };
  const submit = () => void (mode === "single" ? addOne() : addMany());
  const modes = [
    { value: "single" as const, label: t("proxies.mode_single"), icon: <SquarePen /> },
    { value: "bulk" as const, label: t("proxies.mode_bulk"), icon: <ListPlus /> },
  ];
  const props = { service, onService };
  return (
    <Dialog open={open} onOpenChange={(next) => !next && close()} icon={Globe} hue="cyan" title={t("proxies.add_title")}
      footer={<Footer mode={mode} single={single} bulk={bulk} onClose={close} onSubmit={submit} />}>
      <div className="flex flex-col gap-4">
        <Segmented testId="proxy-mode" value={mode} options={modes} onChange={setMode} />
        {mode === "single" ? <SingleForm single={single} {...props} /> : <BulkForm bulk={bulk} {...props} />}
      </div>
    </Dialog>
  );
}
