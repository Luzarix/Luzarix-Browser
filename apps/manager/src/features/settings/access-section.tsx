import { Copy, KeyRound, RefreshCw } from "lucide-react";
import { useI18n } from "@/i18n/i18n";
import type { RemoteAccessStatus, ServiceSettings } from "@/shared/api/types";
import { errorText } from "@/shared/lib/error-text";
import { Button } from "@/shared/ui/button";
import { Card } from "@/shared/ui/card";
import { useConfirm } from "@/shared/ui/confirm-dialog";
import { CopyText } from "@/shared/ui/copy-text";
import { Field, Input, Line, TextArea } from "@/shared/ui/input";
import { Segmented } from "@/shared/ui/segmented";
import { SwitchRow } from "@/shared/ui/switch-row";
import { useToast } from "@/shared/ui/toaster";
import { parseOrigins, reachOf, withReach, type Reach } from "./access";
import { NumberField, type Change } from "./sections";
import { useRemoteAccess, type RemoteAccessState } from "./use-remote-access";

type Access = ServiceSettings["remote_access"];

/** The API over the network (WebSocket): off until turned on; beyond this computer only with TLS. `round` grows when
 * the settings are saved: the service listens, or not, by then. */
export function AccessSection({ draft, change, round }: { draft: ServiceSettings; change: Change; round: number }) {
  const { t } = useI18n();
  const remote = useRemoteAccess(round);
  const access = draft.remote_access;
  const set = (next: (access: Access) => Access) => change((d) => ({ ...d, remote_access: next(d.remote_access) }));
  return (
    <Card hue="violet" icon={KeyRound} title={t("settings.access")}>
      <SwitchRow testId="remote-switch" label={t("settings.remote")} hint={t("settings.remote_hint")} checked={access.enabled}
        onChange={(enabled) => set((a) => ({ ...a, enabled }))} />
      {access.enabled && <Where access={access} set={set} />}
      {access.enabled && <State status={remote.status} />}
      {access.enabled && <Token remote={remote} />}
    </Card>
  );
}

function Where({ access, set }: { access: Access; set: (next: (access: Access) => Access) => void }) {
  const { t } = useI18n();
  const reach = reachOf(access);
  return (
    <>
      <Field label={t("settings.reach")} hint={t(`settings.reach_hint_${reach}`)}>
        <Segmented value={reach} onChange={(next: Reach) => set((a) => withReach(a, next))}
          options={(["computer", "address", "all"] as const).map((value) => ({ value, label: t(`settings.reach_${value}`) }))} />
      </Field>
      {reach === "address" && (
        <Field label={t("settings.address")}>
          <Input data-testid="remote-address" defaultValue={access.address} placeholder="192.168.1.10" className="w-60"
            onBlur={(event) => {
              const address = event.target.value.trim();
              if (/^[0-9a-fA-F:.]+$/.test(address)) set((a) => ({ ...a, address }));
              else event.target.value = access.address ?? "";
            }} />
        </Field>
      )}
      <NumberField label={t("settings.port")} hint={t("settings.port_hint")} value={access.port ?? 0} min={0} max={65535}
        onChange={(port) => set((a) => ({ ...a, port: port === 0 ? undefined : port }))} />
      <Field label={t("settings.origins")} hint={t("settings.origins_hint")}>
        <TextArea mono defaultValue={(access.origins ?? []).join("\n")} rows={2} spellCheck={false} placeholder="https://panel.example"
          onBlur={(event) => {
            const origins = parseOrigins(event.target.value);
            event.target.value = origins.join("\n");
            set((a) => ({ ...a, origins }));
          }} />
      </Field>
    </>
  );
}

/** Where the service listens now, the certificate clients pin, or why it does not listen. */
function State({ status }: { status: RemoteAccessStatus | null }) {
  const { t, tp } = useI18n();
  if (!status?.listening) {
    const error = status?.error;
    const reason = error?.reason === "other" ? error.message : t(`settings.remote_error_${error?.reason}`);
    const text = error ? t("settings.remote_failed", { reason }) : t("settings.remote_not_yet");
    return <p data-testid="remote-state" className={error ? "text-[13px] text-warning" : "text-[13px] text-text-3"}>{text}</p>;
  }
  const { address, port, fingerprint } = status.listening;
  const everywhere = address === "0.0.0.0" || address === "::";
  const host = everywhere ? t("settings.remote_any_address") : address.includes(":") ? `[${address}]` : address;
  return (
    <>
      <Line label={t("settings.remote_url")} hint={tp("settings.remote_clients", status.clients)}>
        <CopyText testId="remote-state" text={`${fingerprint ? "wss" : "ws"}://${host}:${port}`} />
      </Line>
      {fingerprint && (
        <Line label={t("settings.fingerprint")} hint={t("settings.fingerprint_hint")}>
          <CopyText testId="remote-fingerprint" text={fingerprint} />
        </Line>
      )}
    </>
  );
}

function Token({ remote }: { remote: RemoteAccessState }) {
  const { t } = useI18n();
  const toast = useToast();
  const confirm = useConfirm();
  const replace = async () => {
    const sure = await confirm({
      title: t("settings.token_replace_title"), text: t("settings.token_replace_text"), confirm: t("settings.token_replace"), danger: true,
    });
    if (sure && (await remote.replaceToken())) toast(t("settings.token_replaced"));
  };
  const copy = async () => {
    if (await remote.copyToken()) toast(t("settings.token_copied"));
  };
  return (
    <Line label={t("settings.token")} hint={t("settings.token_hint")}>
      <div className="flex flex-wrap items-center gap-2">
        <Button data-testid="token-copy" size="sm" variant="secondary" onClick={() => void copy()}><Copy />{t("settings.token_copy")}</Button>
        <Button data-testid="token-replace" size="sm" variant="secondary" onClick={() => void replace()}><RefreshCw />{t("settings.token_replace")}</Button>
        {remote.error && <span className="text-[12px] text-warning">{errorText(t, remote.error)}</span>}
      </div>
    </Line>
  );
}
