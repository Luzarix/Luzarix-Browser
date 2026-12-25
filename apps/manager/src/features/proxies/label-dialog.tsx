import * as React from "react";
import { Tag } from "lucide-react";
import { useI18n } from "@/i18n/i18n";
import { asCommandError } from "@/shared/api/invoke";
import { proxiesApi } from "@/shared/api/proxies";
import type { CommandError, ProxyInfo } from "@/shared/api/types";
import { errorText } from "@/shared/lib/error-text";
import { tagsFrom } from "@/shared/lib/tags";
import { Button } from "@/shared/ui/button";
import { Dialog } from "@/shared/ui/dialog";
import { Field, Input } from "@/shared/ui/input";

function LabelForm({ proxy, onClose, onSaved }: { proxy: ProxyInfo; onClose: () => void; onSaved: () => void }) {
  const { t } = useI18n();
  const [name, setName] = React.useState(proxy.name ?? "");
  const [tags, setTags] = React.useState((proxy.tags ?? []).join(", "));
  const [error, setError] = React.useState<CommandError | null>(null);
  const save = async (event: React.FormEvent) => {
    event.preventDefault();
    try {
      await proxiesApi.label(proxy.id, name, tagsFrom(tags));
      onSaved();
      onClose();
    } catch (thrown) {
      setError(asCommandError(thrown));
    }
  };
  return (
    <form onSubmit={(event) => void save(event)} className="flex flex-col gap-4">
      <Field label={t("proxies.name")} hint={t("proxies.name_hint")}>
        <Input data-testid="proxy-name" autoFocus value={name} maxLength={128} placeholder={`${proxy.host}:${proxy.port}`} onChange={(event) => setName(event.target.value)} />
      </Field>
      <Field label={t("create.tags")} hint={t("create.tags_hint")}>
        <Input data-testid="proxy-tags" value={tags} placeholder="eu, mobile" onChange={(event) => setTags(event.target.value)} />
      </Field>
      {error && <p className="text-[12px] text-warning">{errorText(t, error)}</p>}
      <div className="flex justify-end gap-2 pt-1">
        <Button type="button" variant="ghost" onClick={onClose}>{t("editor.cancel")}</Button>
        <Button data-testid="proxy-label-save" type="submit">{t("proxies.save")}</Button>
      </div>
    </form>
  );
}

/** The name and tags of one proxy. */
export function LabelDialog({ proxy, onClose, onSaved }: { proxy: ProxyInfo | null; onClose: () => void; onSaved: () => void }) {
  const { t } = useI18n();
  return (
    <Dialog open={proxy !== null} onOpenChange={(open) => !open && onClose()} icon={Tag} hue="cyan" title={t("proxies.label_title")}
      description={proxy ? `${proxy.host}:${proxy.port}` : ""} className="w-[min(460px,94vw)]">
      {proxy && <LabelForm key={proxy.id} proxy={proxy} onClose={onClose} onSaved={onSaved} />}
    </Dialog>
  );
}
