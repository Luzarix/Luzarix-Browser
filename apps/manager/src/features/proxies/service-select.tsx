import * as React from "react";
import { Globe, Pencil } from "lucide-react";
import { useI18n } from "@/i18n/i18n";
import { AUTOMATIC, CHECK_SERVICES, serviceUrl } from "@/shared/lib/check-service";
import { Button } from "@/shared/ui/button";
import type { Choice } from "@/shared/ui/choice-list";
import { Dialog } from "@/shared/ui/dialog";
import { Field, Input } from "@/shared/ui/input";
import { Select } from "@/shared/ui/select";

const OWN = "own";

function OwnService({ onClose, onChoose }: { onClose: () => void; onChoose: (service: string) => void }) {
  const { t } = useI18n();
  const [text, setText] = React.useState("");
  const url = serviceUrl(text);
  const submit = (event: React.FormEvent) => {
    event.preventDefault();
    // The form of the dialog under this one is not sent.
    event.stopPropagation();
    if (url) onChoose(url);
  };
  return (
    <form onSubmit={submit} className="flex flex-col gap-4">
      <Field label={t("proxies.service_address")} hint={t("proxies.service_address_hint")}>
        <Input data-testid="own-service" autoFocus value={text} placeholder="https://ip.example.com/" onChange={(event) => setText(event.target.value)} />
      </Field>
      <div className="flex justify-end gap-2">
        <Button variant="ghost" onClick={onClose}>{t("confirm.cancel")}</Button>
        <Button type="submit" disabled={!url}>{t("proxies.service_use")}</Button>
      </div>
    </form>
  );
}

/** Which service tells the exit IP in a check: several by themselves, one of the known ones, or the user's own. */
export function ServiceSelect({ value, onChange, disabled, className }: { value: string; onChange: (service: string) => void; disabled?: boolean; className?: string }) {
  const { t } = useI18n();
  const [writing, setWriting] = React.useState(false);
  const known = CHECK_SERVICES.some((service) => service.url === value);
  const choices: Choice[] = [
    { value: AUTOMATIC, label: t("proxies.service_auto"), icon: <Globe /> },
    ...CHECK_SERVICES.map((service) => ({ value: service.url, label: service.name, icon: <Globe /> })),
    ...(value && !known ? [{ value, label: value.replace(/^https?:\/\/|\/$/g, ""), icon: <Globe /> }] : []),
    { value: OWN, label: t("proxies.service_own"), icon: <Pencil /> },
  ];
  return (
    <>
      <Select testId="check-service" aria-label={t("proxies.service")} value={value} choices={choices} disabled={disabled} className={className}
        onChange={(next) => (next === OWN ? setWriting(true) : onChange(next))} />
      <Dialog open={writing} onOpenChange={setWriting} icon={Globe} hue="cyan" title={t("proxies.service_own_title")} className="w-[min(440px,92vw)]">
        <OwnService onClose={() => setWriting(false)}
          onChoose={(service) => {
            setWriting(false);
            onChange(service);
          }} />
      </Dialog>
    </>
  );
}
