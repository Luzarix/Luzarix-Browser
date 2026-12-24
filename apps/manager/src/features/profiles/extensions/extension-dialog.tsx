import { Puzzle } from "lucide-react";
import { useI18n } from "@/i18n/i18n";
import { Button } from "@/shared/ui/button";
import { Dialog } from "@/shared/ui/dialog";
import { AddExtension } from "./add-extension";
import { useAdd } from "./use-add";

function Contents({ ids, onClose }: { ids: string[]; onClose: () => void }) {
  const { library, busy, add } = useAdd(ids);
  return (
    <AddExtension library={library} busy={busy} onAdd={async (sources) => {
      if ((await add(sources)) === ids.length) onClose();
    }} />
  );
}

/** Adds an extension to the selected profiles (null: closed); stays open while a profile did not take it. */
export function ExtensionDialog({ ids, onClose }: { ids: string[] | null; onClose: () => void }) {
  const { t, tp } = useI18n();
  return (
    <Dialog open={ids !== null} onOpenChange={(open) => !open && onClose()} icon={Puzzle} title={t("extensions.dialog_title")} description={tp("extensions.dialog_text", ids?.length ?? 0)}
      footer={<Button variant="ghost" onClick={onClose}>{t("extensions.close")}</Button>}>
      {ids && <Contents ids={ids} onClose={onClose} />}
    </Dialog>
  );
}
