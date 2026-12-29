import { Folder as FolderIcon } from "lucide-react";
import { useI18n } from "@/i18n/i18n";
import { Field } from "@/shared/ui/input";
import { SuggestInput } from "@/shared/ui/suggest-input";
import { COLOR_MARKS } from "../marks";
import { folderKey, LONGEST_NAME, type Folder } from "./list";

/** The folder of a profile: one of those there are, or the name of a new one. */
export function FolderField({ value, folders, onValue }: { value: string; folders: Folder[]; onValue: (folder: string) => void }) {
  const { t } = useI18n();
  const known = value.trim() === "" || folders.some((folder) => folderKey(folder.name) === folderKey(value));
  const suggestions = folders.map(({ name, color }) => ({
    value: name, label: name,
    icon: <FolderIcon className="size-4" style={{ color: color ? COLOR_MARKS[color] : "var(--color-brand-300)" }} />,
  }));
  return (
    <Field label={t("create.folder")} hint={known ? undefined : t("folders.will_be_new")}>
      <SuggestInput data-testid="folder-field" value={value} suggestions={suggestions} maxLength={LONGEST_NAME} placeholder={t("create.folder_none")} onValue={onValue} />
    </Field>
  );
}
