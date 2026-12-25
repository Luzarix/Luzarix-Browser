import * as React from "react";
import { Globe } from "lucide-react";
import { useI18n } from "@/i18n/i18n";
import type { ProxyInfo } from "@/shared/api/types";
import { Button } from "@/shared/ui/button";
import { Dialog } from "@/shared/ui/dialog";
import { Field } from "@/shared/ui/input";
import { Select } from "@/shared/ui/select";
import { proxyChoices } from "./proxy-choices";

interface ProxyDialogProps {
  /** The profiles to give a proxy; `null` closes the dialog. */
  ids: string[] | null;
  proxies: ProxyInfo[];
  onClose: () => void;
  onAssign: (ids: string[], proxy: string | null) => Promise<void>;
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
      <Button variant="ghost" onClick={onClose}>{t("confirm.cancel")}</Button>
      <Button onClick={() => void submit()}>{t("assign.submit")}</Button>
    </>
  );
  return (
    <Dialog open={ids !== null} onOpenChange={(open) => !open && onClose()} icon={Globe} hue="cyan" title={t("assign.title")}
      description={ids ? tp("assign.lead", ids.length) : undefined} footer={footer}>
      <Field label={t("assign.proxy")} hint={proxies.length === 0 ? t("assign.none_listed") : undefined}>
        <Select value={proxy} choices={proxyChoices(proxies, t("assign.no_proxy"))} onChange={setProxy} />
      </Field>
    </Dialog>
  );
}
