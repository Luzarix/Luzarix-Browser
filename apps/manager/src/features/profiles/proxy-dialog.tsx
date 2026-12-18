import * as React from "react";
import { useI18n } from "@/i18n/i18n";
import type { ProxyInfo } from "@/shared/api/types";
import { flag } from "@/shared/lib/format";
import { Button } from "@/shared/ui/button";
import { Dialog } from "@/shared/ui/dialog";
import { Field } from "@/shared/ui/input";
import { Select } from "@/shared/ui/select";

interface ProxyDialogProps {
  /** The profiles to give a proxy; `null` closes the dialog. */
  ids: string[] | null;
  proxies: ProxyInfo[];
  onClose: () => void;
  onAssign: (ids: string[], proxy: string | null) => Promise<void>;
}

function label(proxy: ProxyInfo): string {
  const exit = proxy.last_check?.ok && proxy.last_check.exit ? ` · ${flag(proxy.last_check.exit.country)} ${proxy.last_check.exit.country}` : "";
  return `${proxy.name ?? `${proxy.host}:${proxy.port}`} (${proxy.protocol})${exit}`;
}

/** Gives the selected profiles one proxy from the list, or none. The proxies themselves are added on Proxies. */
export function ProxyDialog({ ids, proxies, onClose, onAssign }: ProxyDialogProps) {
  const { t, tp } = useI18n();
  const [proxy, setProxy] = React.useState("");
  const submit = async () => {
    if (!ids) return;
    onClose();
    await onAssign(ids, proxy || null);
  };
  const footer = (
    <>
      <Button variant="ghost" size="sm" onClick={onClose}>{t("confirm.cancel")}</Button>
      <Button size="sm" onClick={() => void submit()}>{t("assign.submit")}</Button>
    </>
  );
  return (
    <Dialog open={ids !== null} onOpenChange={(open) => !open && onClose()} title={t("assign.title")}
      description={ids ? tp("assign.lead", ids.length) : undefined} footer={footer}>
      <Field label={t("assign.proxy")} hint={proxies.length === 0 ? t("assign.none_listed") : undefined}>
        <Select value={proxy} onChange={(event) => setProxy(event.target.value)}>
          <option value="">{t("assign.no_proxy")}</option>
          {proxies.map((each) => <option key={each.id} value={each.id}>{label(each)}</option>)}
        </Select>
      </Field>
    </Dialog>
  );
}
