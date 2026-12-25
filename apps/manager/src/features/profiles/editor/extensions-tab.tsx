import { LoaderCircle } from "lucide-react";
import { useI18n } from "@/i18n/i18n";
import type { ExtensionInfo } from "@/shared/api/extensions";
import { errorText } from "@/shared/lib/error-text";
import { useConfirm } from "@/shared/ui/confirm-dialog";
import { AddExtension } from "../extensions/add-extension";
import { ExtensionRow } from "../extensions/extension-row";
import { useAdd } from "../extensions/use-add";
import { useExtensions, type Extensions } from "../extensions/use-extensions";
import type { Editor } from "./use-editor";

function List({ extensions, items }: { extensions: Extensions; items: ExtensionInfo[] }) {
  const { t } = useI18n();
  const confirm = useConfirm();
  const remove = async ({ id, name, in_every_chrome: standard }: ExtensionInfo) => {
    const sure = await confirm({ title: t("extensions.remove_title", { name }), text: t(standard ? "extensions.remove_standard_text" : "extensions.remove_text"), confirm: t("extensions.remove"), danger: true });
    if (sure) await extensions.remove(id);
  };
  return (
    <ul data-testid="extensions-list" className="lx-group flex flex-col divide-y divide-white/[0.07]">
      {items.map((item) => (
        <ExtensionRow key={item.id} extension={item} busy={extensions.busy === item.id} onRemove={() => void remove(item)}
          onEnable={(enabled) => void extensions.change(item.id, { enabled })} onPin={(pinned) => void extensions.change(item.id, { pinned })} />
      ))}
    </ul>
  );
}

function Contents({ id, editor }: { id: string; editor: Editor }) {
  const { t } = useI18n();
  const extensions = useExtensions(id, editor.reread);
  const adding = useAdd([id]);
  const { list, error } = extensions;
  const add = async (sources: Parameters<typeof adding.add>[0]) => {
    await adding.add(sources);
    await editor.reread();
    extensions.reload();
  };
  return (
    <div className="flex flex-col gap-4">
      <AddExtension library={adding.library} busy={adding.busy} onAdd={add} />
      {error && <p className="text-[12px] text-warning">{errorText(t, error)}</p>}
      {!list && !error && <LoaderCircle className="mx-auto size-5 animate-spin-slow text-text-3" />}
      {list && list.length > 0 && <List extensions={extensions} items={list} />}
      {list?.length === 0 && <p data-testid="extensions-none" className="py-2 text-center text-[13px] text-text-3">{t("extensions.none")}</p>}
      <p className="text-[12px] text-text-3">{t(editor.running ? "extensions.hint_running" : "extensions.hint_stopped")}</p>
    </div>
  );
}

/** The profile's extensions: every change takes effect at once, without Save. */
export function ExtensionsTab({ editor }: { editor: Editor }) {
  const id = editor.info?.profile.id;
  return id ? <Contents key={id} id={id} editor={editor} /> : null;
}
