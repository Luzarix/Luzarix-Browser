import { Copy, Eye, FileOutput, FolderInput, Pencil, RefreshCw, ShieldCheck, Trash2 } from "lucide-react";
import { useI18n } from "@/i18n/i18n";
import type { ProfileRow } from "@/shared/api/types";
import { AnchoredMenu, type MenuItem } from "@/shared/ui/menu";
import { isActive } from "./store";

export interface OpenMenu {
  row: ProfileRow;
  anchor: DOMRect;
}

interface RowMenuProps {
  open: OpenMenu | null;
  onClose: () => void;
  onEdit: (id: string) => void;
  onLive: (row: ProfileRow) => void;
  onCheck: (id: string) => void;
  /** Another address for a running profile that goes through Tor. */
  onChangeExit: (id: string) => void;
  onTransfer: (id: string) => void;
  onCopy: (row: ProfileRow) => void;
  /** Where the profile can be moved. */
  moves: (row: ProfileRow) => MenuItem[];
  onDelete: (id: string) => void;
}

/** The actions of one row, in the one menu the table shares. */
export function RowMenu({ open, onClose, onEdit, onLive, onCheck, onChangeExit, onTransfer, onCopy, moves, onDelete }: RowMenuProps) {
  const { t } = useI18n();
  const row = open?.row;
  const items: MenuItem[] = row
    ? [
        { label: t("action.live"), icon: Eye, disabled: row.status !== "running", onSelect: () => onLive(row) },
        { label: t("action.edit"), icon: Pencil, onSelect: () => onEdit(row.id) },
        { label: t("action.check"), icon: ShieldCheck, onSelect: () => onCheck(row.id) },
        ...(row.tor ? [{ label: t("action.change_exit"), icon: RefreshCw, disabled: row.status !== "running", onSelect: () => onChangeExit(row.id) }] : []),
        { label: t("action.clone"), apart: true, icon: Copy, disabled: isActive(row.status), onSelect: () => onCopy(row) },
        { label: t("action.move"), icon: FolderInput, items: moves(row) },
        { label: t("action.transfer"), icon: FileOutput, disabled: isActive(row.status), onSelect: () => onTransfer(row.id) },
        { label: t("action.delete"), apart: true, icon: Trash2, danger: true, onSelect: () => onDelete(row.id) },
      ]
    : [];
  return <AnchoredMenu anchor={open?.anchor ?? null} items={items} onClose={onClose} />;
}
