import * as React from "react";
import { Folder, Inbox } from "lucide-react";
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
        "flex h-8 items-center gap-2 rounded-[10px] border px-3 text-[13px] transition-[background,border-color] duration-150",
        active ? "border-brand-400/60 bg-brand-500/15 text-foreground" : "border-white/[0.07] text-text-2 hover:bg-white/[0.05]",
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
      <Button variant="ghost" size="sm" onClick={onClose}>
        {t("confirm.cancel")}
      </Button>
      <Button size="sm" onClick={() => void submit()}>
        {t("move.submit")}
      </Button>
    </>
  );
  return (
    <Dialog open={ids !== null} onOpenChange={(open) => !open && onClose()} title={t("move.title")} description={t("move.lead")} footer={footer}>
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
