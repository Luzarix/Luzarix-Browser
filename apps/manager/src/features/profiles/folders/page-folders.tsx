/** The folders of the profile page: the panel, and where the menus move profiles. */

import * as React from "react";
import { useI18n } from "@/i18n/i18n";
import { AnchoredMenu, type MenuItem } from "@/shared/ui/menu";
import { isActive } from "../store";
import type { PageState } from "../use-page";
import { DragGhost } from "./drag-ghost";
import { FoldersPanel } from "./folders-panel";
import { folderKey, idsIn } from "./list";
import { moveItems } from "./menu-items";
import { FolderDialog } from "./folder-dialog";

/** The panel, wired to the page. */
export function PageFolders({ page }: { page: PageState }) {
  const { data, filter, folders, folderActions, actions } = page;
  const { drag } = page.drag;
  const ids = (folder: string) => idsIn(data.rows, folder);
  const ableIn = (folder: string) => {
    const rows = ids(folder).flatMap((id) => data.byId.get(id) ?? []);
    return { start: rows.some((row) => !isActive(row.status) && !row.transferred), stop: rows.some((row) => isActive(row.status)) };
  };
  return (
    <>
      <FoldersPanel list={folders} read={data.read} offline={page.offline} folder={filter.folder} onFolder={(folder) => page.setFilter({ ...filter, folder })}
        over={drag?.over} actions={folderActions} ableIn={ableIn}
        onNewProfile={(name) => {
          page.setFilter({ ...filter, folder: { kind: "folder", name } });
          page.setCreating(true);
        }}
        onStart={(folder) => void actions.start(ids(folder))} onStop={(folder) => void actions.stop(ids(folder))} />
      {drag && <DragGhost drag={drag} name={data.byId.get(drag.ids[0])?.name} />}
    </>
  );
}

/** Where these profiles can be moved, for a menu. */
export function useMoves(page: PageState): (ids: string[]) => MenuItem[] {
  const { t } = useI18n();
  const { data, folders, actions, setMoving } = page;
  return (ids) => {
    const now = new Set(ids.map((id) => folderKey(data.byId.get(id)?.folder ?? "")));
    return moveItems(t, folders.folders, now.size === 1 ? [...now][0] : undefined, (folder) => void actions.move(ids, folder), () => setMoving(ids));
  };
}

/** The menu of the bar of selected profiles, and the dialog behind "New folder…". */
export function MoveMenus({ page }: { page: PageState }) {
  const moves = useMoves(page);
  const { moveMenu, moving, folders, folderActions, actions } = page;
  const items = React.useMemo(() => (moveMenu ? moves(page.selected) : []), [moveMenu, moves, page.selected]);
  return (
    <>
      <AnchoredMenu anchor={moveMenu} align="start" items={items} onClose={() => page.setMoveMenu(null)} />
      <FolderDialog ids={moving} folders={folders.folders} onClose={() => page.setMoving(null)}
        onCreate={async (ids, name, color) => {
          if (await folderActions.create(name, color)) await actions.move(ids, name);
        }} />
    </>
  );
}
