import * as React from "react";
import { useI18n } from "@/i18n/i18n";
import { proxiesApi } from "@/shared/api/proxies";
import type { ProxyInfo, Route } from "@/shared/api/types";
import { Caption } from "@/shared/ui/card";
import { Field, TextArea } from "@/shared/ui/input";
import { Segmented } from "@/shared/ui/segmented";
import { Select } from "@/shared/ui/select";
import { SwitchRow } from "@/shared/ui/switch-row";
import { ExitNow } from "../route/exit-now";
import { rerouted, wayOf, webrtcModes } from "../route/route";
import { RouteField } from "../route/route-field";
import type { Editor, FieldsEditor } from "./use-editor";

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

/** How the profile reaches the internet, and how WebRTC and QUIC go there (`network`). */
export function NetworkTab({ editor }: { editor: Editor }) {
  const proxies = useProxies();
  const network = editor.draft?.network;
  if (!network) return null;
  return (
    <div className="flex flex-col gap-4">
      <RouteField route={network} proxies={proxies} onChange={(route) => route && editor.edit("network", rerouted(network, route))} />
      <ExitNow editor={editor} />
      <NetworkFields editor={editor} />
    </div>
  );
}

/** How WebRTC and QUIC go through the chosen way. */
export function NetworkFields({ editor, way }: { editor: FieldsEditor; way?: Route }) {
  const { t } = useI18n();
  const network = editor.draft?.network;
  if (!network) return null;
  const { webrtc } = network;
  const fitting = webrtcModes(way ?? network);
  const modes = fitting.includes(webrtc) ? fitting : [...fitting, webrtc];
  const tor = wayOf(way ?? network) === "tor";
  const through = tor && webrtc === "auto" ? "auto_tor" : webrtc;
  return (
    <div className="flex flex-col gap-4">
      <Field label={t("editor.webrtc")} hint={t(`editor.webrtc_${through}`)}>
        <Select value={webrtc} choices={modes.map((mode) => ({ value: mode, label: t(`value.${mode}`) }))} onChange={(mode) => editor.edit("network.webrtc", mode)} />
      </Field>
      <Field label={t("editor.quic")} hint={t(tor ? "editor.quic_hint_tor" : "editor.quic_hint")}>
        <Select value={network.quic} choices={["auto", "disabled"].map((mode) => ({ value: mode, label: t(`value.${mode}`) }))} onChange={(mode) => editor.edit("network.quic", mode)} />
      </Field>
    </div>
  );
}

/** What happens at start (`start`), how input reaches pages (`behavior`) and the developer block (`automation.cdp`). */
export function StartTab({ editor }: { editor: FieldsEditor }) {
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
        <TextArea mono defaultValue={urls} rows={3} onBlur={(event) => setUrls(event.target.value)} />
      </Field>
      <section className="lx-group flex flex-col gap-3 p-4">
        <Caption>{t("editor.developer")}</Caption>
        <SwitchRow label={t("editor.cdp")} hint={t("editor.cdp_hint")} checked={draft.automation.cdp}
          onChange={(on) => editor.edit("automation.cdp", on)} />
      </section>
    </div>
  );
}
