import * as React from "react";
import { useI18n } from "@/i18n/i18n";
import { proxiesApi } from "@/shared/api/proxies";
import type { ProxyInfo } from "@/shared/api/types";
import { Field } from "@/shared/ui/input";
import { Segmented } from "@/shared/ui/segmented";
import { Select } from "@/shared/ui/select";
import { Switch } from "@/shared/ui/switch";
import type { Editor } from "./use-editor";

const WEBRTC = ["auto", "proxy_udp", "tcp_only", "disabled", "direct"] as const;

function proxyLabel(proxy: ProxyInfo): string {
  const where = proxy.last_check?.exit ? ` · ${proxy.last_check.exit.country}` : "";
  return `${proxy.name ?? `${proxy.host}:${proxy.port}`} (${proxy.protocol})${where}`;
}

function useProxies(): ProxyInfo[] {
  const [proxies, setProxies] = React.useState<ProxyInfo[]>([]);
  React.useEffect(() => {
    let live = true;
    proxiesApi.all().then(
      (list) => {
        if (live) setProxies(list);
      },
      () => undefined,
    );
    return () => {
      live = false;
    };
  }, []);
  return proxies;
}

/** The profile's proxy and how WebRTC and QUIC go through it (`network`). */
export function NetworkTab({ editor }: { editor: Editor }) {
  const { t } = useI18n();
  const proxies = useProxies();
  const network = editor.draft?.network;
  if (!network) return null;
  return (
    <div className="flex flex-col gap-4">
      <Field label={t("editor.proxy")} hint={t("editor.proxy_hint")}>
        <Select value={network.proxy ?? ""} onChange={(event) => editor.edit("network.proxy", event.target.value || undefined)}>
          <option value="">{t("editor.no_proxy")}</option>
          {proxies.map((proxy) => <option key={proxy.id} value={proxy.id}>{proxyLabel(proxy)}</option>)}
        </Select>
      </Field>
      <Field label={t("editor.webrtc")} hint={t(`editor.webrtc_${network.webrtc}`)}>
        <Select value={network.webrtc} onChange={(event) => editor.edit("network.webrtc", event.target.value)}>
          {WEBRTC.map((mode) => <option key={mode} value={mode}>{t(`value.${mode}`)}</option>)}
        </Select>
      </Field>
      <Field label={t("editor.quic")} hint={t("editor.quic_hint")}>
        <Select value={network.quic} onChange={(event) => editor.edit("network.quic", event.target.value)}>
          <option value="auto">{t("value.auto")}</option>
          <option value="disabled">{t("value.disabled")}</option>
        </Select>
      </Field>
    </div>
  );
}

function SwitchRow({ label, hint, checked, onChange }: { label: string; hint: string; checked: boolean; onChange: (on: boolean) => void }) {
  return (
    <div className="flex items-start justify-between gap-4">
      <div className="flex flex-col gap-0.5">
        <span className="text-[13px]">{label}</span>
        <span className="text-[12px] text-text-3">{hint}</span>
      </div>
      <Switch checked={checked} onCheckedChange={onChange} />
    </div>
  );
}

/** What happens at start (`start`), how input reaches pages (`behavior`) and the developer block (`automation.cdp`). */
export function StartTab({ editor }: { editor: Editor }) {
  const { t } = useI18n();
  const draft = editor.draft;
  if (!draft) return null;
  const urls = (draft.start.urls ?? []).join("\n");
  const setUrls = (text: string) => editor.edit("start.urls", text.split(/\s+/).filter((url) => /^https?:\/\/\S+$/.test(url)));
  return (
    <div className="flex flex-col gap-5">
      <Field label={t("editor.window_mode")} hint={t("editor.window_mode_hint")}>
        <Segmented value={draft.start.window_mode} onChange={(mode) => editor.edit("start.window_mode", mode)}
          options={[{ value: "offscreen", label: t("value.offscreen") }, { value: "visible", label: t("value.visible") }]} />
      </Field>
      <Field label={t("editor.input")} hint={t(`editor.input_${String(draft.behavior.input ?? "natural")}`)}>
        <Segmented value={String(draft.behavior.input ?? "natural")} onChange={(mode) => editor.edit("behavior.input", mode)}
          options={[{ value: "natural", label: t("value.natural") }, { value: "direct", label: t("value.direct_input") }]} />
      </Field>
      <SwitchRow label={t("editor.restore")} hint={t("editor.restore_hint")} checked={draft.start.restore_session}
        onChange={(on) => editor.edit("start.restore_session", on)} />
      <Field label={t("editor.urls")} hint={t("editor.urls_hint")}>
        <textarea defaultValue={urls} rows={3} onBlur={(event) => setUrls(event.target.value)}
          className="min-h-20 w-full rounded-[10px] border border-line bg-surface-2/70 px-3 py-2 text-sm focus:border-brand-400/70 focus:outline-none" />
      </Field>
      <section className="flex flex-col gap-3 rounded-[14px] border border-white/[0.07] bg-surface-2/50 p-4">
        <h4 className="text-[11px] font-semibold tracking-[0.08em] text-text-3 uppercase">{t("editor.developer")}</h4>
        <SwitchRow label={t("editor.cdp")} hint={t("editor.cdp_hint")} checked={draft.automation.cdp}
          onChange={(on) => editor.edit("automation.cdp", on)} />
      </section>
    </div>
  );
}
