import { Network } from "lucide-react";
import { useI18n } from "@/i18n/i18n";
import type { ServiceSettings } from "@/shared/api/types";
import { Field, Input } from "@/shared/ui/input";
import { Section, type Change } from "./sections";

export const LIST_CLASS =
  "min-h-20 w-full rounded-[10px] border border-line bg-surface-2/70 px-3 py-2 font-mono text-[13px] focus:border-brand-400/70 focus:outline-none";

/** DNS-over-HTTPS, the services that tell a proxy's exit IP, and the user's own GeoIP database. */
export function NetworkSection({ draft, change }: { draft: ServiceSettings; change: Change }) {
  const { t } = useI18n();
  const services = (draft.ip_check_services ?? []).join("\n");
  return (
    <Section icon={Network} title={t("settings.network")}>
      <Field label={t("settings.doh")} hint={t("settings.doh_hint")}>
        <Input defaultValue={draft.dns_over_https.url} spellCheck={false}
          onBlur={(event) => {
            const url = event.target.value.trim();
            if (!url.startsWith("https://")) {
              event.target.value = draft.dns_over_https.url;
              return;
            }
            if (url !== draft.dns_over_https.url) change((d) => ({ ...d, dns_over_https: { ...d.dns_over_https, url } }));
          }} />
      </Field>
      <Field label={t("settings.doh_addresses")} hint={t("settings.doh_addresses_hint")}>
        <Input key={draft.dns_over_https.url} defaultValue={(draft.dns_over_https.addresses ?? []).join(", ")} spellCheck={false}
          onBlur={(event) => {
            const addresses = event.target.value.split(/[\s,]+/).filter((address) => /^[0-9a-fA-F:.]+$/.test(address));
            change((d) => ({ ...d, dns_over_https: { ...d.dns_over_https, addresses } }));
          }} />
      </Field>
      <Field label={t("settings.ip_services")} hint={t("settings.ip_services_hint")}>
        <textarea defaultValue={services} rows={3} spellCheck={false} className={LIST_CLASS}
          onBlur={(event) => {
            const list = event.target.value.split(/\s+/).filter((url) => /^https?:\/\/\S+$/.test(url));
            change((d) => ({ ...d, ip_check_services: list }));
          }} />
      </Field>
      <Field label={t("settings.geoip")} hint={t("settings.geoip_hint")}>
        <Input defaultValue={draft.geoip_database ?? ""} spellCheck={false}
          onBlur={(event) => {
            const path = event.target.value.trim();
            change((d) => ({ ...d, geoip_database: path === "" ? undefined : path }));
          }} />
      </Field>
    </Section>
  );
}
