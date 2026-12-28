import * as React from "react";
import { FolderPlus } from "lucide-react";
import { useI18n } from "@/i18n/i18n";
import type { ProfileColor } from "@/shared/api/types";
import { Button } from "@/shared/ui/button";
import { Dialog } from "@/shared/ui/dialog";
import { Field, Input } from "@/shared/ui/input";
import { ColorRow } from "../color-row";
import { LONGEST_NAME, nameProblem, type Folder } from "./list";

interface FolderDialogProps {
  /** The profiles to put in it; `null` closes the dialog. */
  ids: string[] | null;
  folders: Folder[];
  onClose: () => void;
  onCreate: (ids: string[], name: string, color?: ProfileColor) => Promise<void>;
}

function Body({ ids, folders, onClose, onCreate }: FolderDialogProps & { ids: string[] }) {
  const { t } = useI18n();
  const [name, setName] = React.useState("");
  const [color, setColor] = React.useState<ProfileColor>();
  const taken = nameProblem(name, folders) !== null;
  const submit = (event: React.FormEvent) => {
    event.preventDefault();
    if (taken || name.trim() === "") return;
    onClose();
    void onCreate(ids, name.trim(), color);
  };
  return (
    <form onSubmit={submit} className="flex flex-col gap-4">
      <Field label={t("folders.name")} error={taken ? t("folders.taken") : undefined}>
        <Input autoFocus data-testid="new-folder-name" value={name} maxLength={LONGEST_NAME} placeholder={t("folders.name_example")} onChange={(event) => setName(event.target.value)} />
      </Field>
      <ColorRow value={color} onChange={setColor} />
      <div className="flex justify-end gap-2 pt-1">
        <Button variant="ghost" onClick={onClose}>{t("confirm.cancel")}</Button>
        <Button type="submit" data-testid="new-folder-create" disabled={taken || name.trim() === ""}>{t("folders.create_and_move")}</Button>
      </div>
    </form>
  );
}

/** A new folder for the profiles that are moved: its name and colour. */
export function FolderDialog(props: FolderDialogProps) {
  const { t, tp } = useI18n();
  const { ids, onClose } = props;
  return (
    <Dialog open={ids !== null} onOpenChange={(open) => !open && onClose()} icon={FolderPlus} title={t("folders.new_title")} className="w-[min(480px,92vw)]"
      description={ids ? tp("folders.new_lead", ids.length) : undefined}>
      {ids && <Body {...props} ids={ids} />}
    </Dialog>
  );
}
