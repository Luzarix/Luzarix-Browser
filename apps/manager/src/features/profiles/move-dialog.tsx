import * as React from "react";
import { Folder, FolderInput, Inbox } from "lucide-react";
import { useI18n } from "@/i18n/i18n";
import { cn } from "@/shared/lib/cn";
import { Button } from "@/shared/ui/button";
import { Dialog } from "@/shared/ui/dialog";
import { Field, Input } from "@/shared/ui/input";

interface MoveDialogProps {
  /** The profiles to move; `null` closes the dialog. */
  ids: string[] | null;
  folders: string[];
  onClose: () => void;
  onMove: (ids: string[], folder: string | null) => Promise<void>;
}

function Choice({ icon: Icon, label, active, onClick }: { icon: typeof Folder; label: string; active: boolean; onClick: () => void }) {
  return (
    <button
      type="button"
      onClick={onClick}
      className={cn(
        "flex h-8 cursor-pointer items-center gap-2 rounded-full border px-3.5 text-[13px] font-medium outline-none transition-colors duration-100 focus-visible:shadow-glow",
        active ? "border-brand-300/60 bg-brand-500 text-white" : "border-white/12 bg-white/[0.045] text-text-2 hover:border-brand-300/45 hover:text-foreground",
      )}
    >
      <Icon className="size-4" />
      {label}
    </button>
  );
}

/** Moves profiles to an existing folder, a new one (typed), or out of every folder. */
export function MoveDialog({ ids, folders, onClose, onMove }: MoveDialogProps) {
  const { t } = useI18n();
  const [folder, setFolder] = React.useState("");
  const [shownFor, setShownFor] = React.useState<string[] | null>(null);
  if (ids !== shownFor) {
    setShownFor(ids);
    setFolder("");
  }
  const submit = async (event?: React.FormEvent) => {
    event?.preventDefault();
    if (!ids) return;
    onClose();
    await onMove(ids, folder.trim() || null);
  };
  const footer = (
    <>
      <Button variant="ghost" onClick={onClose}>
        {t("confirm.cancel")}
      </Button>
      <Button onClick={() => void submit()}>
        {t("move.submit")}
      </Button>
    </>
  );
  return (
    <Dialog open={ids !== null} onOpenChange={(open) => !open && onClose()} icon={FolderInput} title={t("move.title")} description={t("move.lead")} footer={footer}>
      <form onSubmit={submit} className="flex flex-col gap-4">
        <Field label={t("move.folder")}>
          <Input autoFocus value={folder} maxLength={120} placeholder={t("move.root")} onChange={(event) => setFolder(event.target.value)} />
        </Field>
        <div className="flex flex-wrap gap-2">
          <Choice icon={Inbox} label={t("move.root")} active={folder.trim() === ""} onClick={() => setFolder("")} />
          {folders.map((name) => (
            <Choice key={name} icon={Folder} label={name} active={folder.trim() === name} onClick={() => setFolder(name)} />
          ))}
        </div>
        <button type="submit" hidden />
      </form>
    </Dialog>
  );
}
