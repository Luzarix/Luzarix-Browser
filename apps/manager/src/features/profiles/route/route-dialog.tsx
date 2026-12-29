import * as React from "react";
import { Globe } from "lucide-react";
import { useI18n } from "@/i18n/i18n";
import type { ProxyInfo, Route } from "@/shared/api/types";
import { Button } from "@/shared/ui/button";
import { Dialog } from "@/shared/ui/dialog";
import { RouteField } from "./route-field";

interface RouteDialogProps {
  /** The profiles to give a way to the internet; `null` closes the dialog. */
  ids: string[] | null;
  proxies: ProxyInfo[];
  onClose: () => void;
  onAssign: (ids: string[], route: Route) => Promise<void>;
}

/** Gives the selected profiles one way to the internet. The proxies themselves are added on Proxies. */
export function RouteDialog({ ids, proxies, onClose, onAssign }: RouteDialogProps) {
  const { t, tp } = useI18n();
  const [route, setRoute] = React.useState<Route | null>({});
  const submit = async () => {
    if (!ids || !route) return;
    onClose();
    await onAssign(ids, route);
  };
  const footer = (
    <>
      <Button variant="ghost" onClick={onClose}>{t("confirm.cancel")}</Button>
      <Button data-testid="assign-submit" disabled={route === null} onClick={() => void submit()}>{t("assign.submit")}</Button>
    </>
  );
  return (
    <Dialog open={ids !== null} onOpenChange={(open) => !open && onClose()} icon={Globe} hue="cyan" title={t("assign.title")}
      description={ids ? tp("assign.lead", ids.length) : undefined} footer={footer}>
      <RouteField route={route ?? {}} proxies={proxies} onChange={setRoute} />
    </Dialog>
  );
}
