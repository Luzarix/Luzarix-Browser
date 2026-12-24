import * as React from "react";
import { ChevronRight, Eye, EyeOff } from "lucide-react";
import { useI18n } from "@/i18n/i18n";
import { cn } from "@/shared/lib/cn";
import { errorText } from "@/shared/lib/error-text";
import { PROTOCOLS } from "@/shared/lib/proxy-lines";
import { Field, Input } from "@/shared/ui/input";
import { Segmented } from "@/shared/ui/segmented";
import { CheckCard } from "./check-card";
import type { Single } from "./use-single";

const TYPES = PROTOCOLS.map((protocol) => ({ value: protocol, label: protocol.toUpperCase() }));

function Address({ single }: { single: Single }) {
  const { t } = useI18n();
  const { fields, change, paste } = single;
  const onPaste = (event: React.ClipboardEvent) => {
    if (paste(event.clipboardData.getData("text"))) event.preventDefault();
  };
  return (
    <div className="flex flex-col gap-1.5">
      <div className="grid grid-cols-[minmax(0,1fr)_110px] gap-3">
        <Field label={t("proxies.host")}>
          <Input data-testid="proxy-host" autoFocus value={fields.host} placeholder="203.0.113.5" onPaste={onPaste} onChange={(event) => change({ host: event.target.value })} />
        </Field>
        <Field label={t("proxies.port")}>
          <Input data-testid="proxy-port" inputMode="numeric" value={fields.port} maxLength={5} placeholder="1080" onPaste={onPaste}
            onChange={(event) => change({ port: event.target.value.replace(/\D/g, "") })} />
        </Field>
      </div>
      <span className="text-[12px] text-text-3">{t("proxies.paste_hint")}</span>
    </div>
  );
}

function Account({ single }: { single: Single }) {
  const { t } = useI18n();
  const [shown, setShown] = React.useState(false);
  const { fields, change } = single;
  const Icon = shown ? EyeOff : Eye;
  const socks4 = fields.protocol === "socks4";
  return (
    <div className="grid grid-cols-2 gap-3">
      <Field label={t("proxies.user")}>
        <Input data-testid="proxy-user" value={fields.user} placeholder={t("proxies.optional")} onChange={(event) => change({ user: event.target.value })} />
      </Field>
      <Field label={t("proxies.password")}>
        <div className="relative">
          <Input data-testid="proxy-password" type={shown ? "text" : "password"} autoComplete="new-password" disabled={socks4} value={socks4 ? "" : fields.password}
            placeholder={t(socks4 ? "proxies.no_password" : "proxies.optional")} className="pr-10 disabled:opacity-45" onChange={(event) => change({ password: event.target.value })} />
          <button type="button" tabIndex={-1} disabled={socks4} aria-label={t(shown ? "proxies.password_hide" : "proxies.password_show")} onClick={() => setShown(!shown)}
            className="absolute top-1/2 right-3 -translate-y-1/2 cursor-pointer text-text-3 hover:text-foreground disabled:hidden">
            <Icon className="size-4" />
          </button>
        </div>
      </Field>
    </div>
  );
}

function Extras({ single }: { single: Single }) {
  const { t } = useI18n();
  const [open, setOpen] = React.useState(false);
  const { fields, change } = single;
  return (
    <div className="flex flex-col gap-3">
      <button type="button" aria-expanded={open} onClick={() => setOpen(!open)} className="flex w-fit cursor-pointer items-center gap-1.5 text-[13px] text-text-2 hover:text-foreground">
        <ChevronRight className={cn("size-4 transition-transform duration-200 ease-lx", open && "rotate-90")} />
        {t("proxies.extras")}
      </button>
      {open && (
        <>
          <div className="grid grid-cols-2 gap-3">
            <Field label={t("proxies.name")}>
              <Input value={fields.name} maxLength={128} placeholder={t("proxies.optional")} onChange={(event) => change({ name: event.target.value })} />
            </Field>
            <Field label={t("create.tags")}>
              <Input value={fields.tags} placeholder="eu, mobile" onChange={(event) => change({ tags: event.target.value })} />
            </Field>
          </div>
          <Field label={t("proxies.rotate_link")} hint={t("proxies.rotate_link_hint")}>
            <Input value={fields.rotate} placeholder="https://" onChange={(event) => change({ rotate: event.target.value })} />
          </Field>
        </>
      )}
    </div>
  );
}

/** One proxy written by hand (or pasted whole into the address), checked before it is added. */
export function SingleForm({ single, service, onService }: { single: Single; service: string; onService: (service: string) => void }) {
  const { t } = useI18n();
  return (
    <div className="flex flex-col gap-3.5">
      <Segmented testId="proxy-type" value={single.fields.protocol} options={TYPES} onChange={(protocol) => single.change({ protocol })} />
      <Address single={single} />
      <Account single={single} />
      <CheckCard single={single} service={service} onService={onService} />
      <Extras single={single} />
      {single.listed && <p className="text-[13px] text-warning">{t("proxies.listed")}</p>}
      {single.error && <p className="text-[13px] text-warning">{errorText(t, single.error)}</p>}
    </div>
  );
}
