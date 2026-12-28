import * as React from "react";
import { useLatest } from "@/shared/lib/hooks";
import type { PageLink } from "@/shared/lib/use-reconnect";
import { applyFilter, NO_FILTER, type Filter } from "./filters";
import { useFolderActions } from "./folders/use-folder-actions";
import { useFolders } from "./folders/use-folders";
import { useProfileDrag } from "./folders/use-drag";
import type { RowHandlers } from "./row";
import type { OpenMenu } from "./row-menu";
import { clickRow, EMPTY_SELECTION, keepOnly, toggleAll, type Selection } from "./selection";
import { useProfileActions } from "./use-actions";
import { useProfiles } from "./use-profiles";
import { useShortcuts } from "./use-shortcuts";

/** How the profiles are shown: the table of all, or the pictures of the running ones. */
export type PageView = "table" | "screens";

/** The dialogs and the menu of the page: what each is open for, `null` when it is closed. */
function useDialogs() {
  const [creating, setCreating] = React.useState(false);
  const [moving, setMoving] = React.useState<string[] | null>(null);
  const [moveMenu, setMoveMenu] = React.useState<DOMRect | null>(null);
  const [menu, setMenu] = React.useState<OpenMenu | null>(null);
  const [editing, setEditing] = React.useState<string | null>(null);
  const [checking, setChecking] = React.useState<string | null>(null);
  const [exporting, setExporting] = React.useState<string[] | null>(null);
  const [importing, setImporting] = React.useState<string | null>(null);
  const [assigning, setAssigning] = React.useState<string[] | null>(null);
  const [extending, setExtending] = React.useState<string[] | null>(null);
  return {
    creating, setCreating, moving, setMoving, moveMenu, setMoveMenu, menu, setMenu, editing, setEditing, checking, setChecking,
    exporting, setExporting, importing, setImporting, assigning, setAssigning, extending, setExtending,
  };
}

/** State of the profile page: data, filter, selection, open dialogs, actions and keys. */
export function usePage({ offline, onReconnect }: PageLink) {
  const data = useProfiles();
  const [filter, setFilter] = React.useState<Filter>(NO_FILTER);
  const [view, setView] = React.useState<PageView>("table");
  const [picked, setPicked] = React.useState<Selection>(EMPTY_SELECTION);
  const dialogs = useDialogs();
  const { setCreating, setEditing, setMenu } = dialogs;
  const searchRef = React.useRef<HTMLInputElement>(null);
  const actions = useProfileActions(data.byId);
  const folders = useFolders(data.rows);
  const folderActions = useFolderActions(folders.reload);

  const visible = React.useMemo(() => applyFilter(data.rows, filter), [data.rows, filter]);
  const order = React.useMemo(() => visible.map((row) => row.id), [visible]);
  // Rows that are gone or filtered out are never acted on.
  const selection = React.useMemo(() => keepOnly(picked, new Set(order)), [picked, order]);
  const names = React.useMemo(() => data.rows.map((row) => row.name), [data.rows]);
  const selected = React.useMemo(() => [...selection.ids], [selection]);
  const drag = useProfileDrag(selection.ids, (ids, folder) => void actions.move(ids, folder));

  const latest = useLatest({ order, actions });
  // Clicks build on the newest selection (several may come before the next render).
  const handlers = React.useMemo<RowHandlers>(
    () => ({
      pick: (id, range) => setPicked((current) => clickRow(current, latest.current.order, id, range)),
      open: (id) => setEditing(id),
      startStop: (row) => void latest.current.actions.toggle([row.id]),
      menu: (row, anchor) => setMenu({ row, anchor }),
    }),
    [latest, setEditing, setMenu],
  );

  useShortcuts({
    create: () => !offline && setCreating(true),
    focusSearch: () => searchRef.current?.focus(),
    toggleSelected: () => void actions.toggle(selected),
    deleteSelected: () => void actions.remove(selected),
    selectAll: () => setPicked(toggleAll(EMPTY_SELECTION, order)),
    clearSelection: () => setPicked(EMPTY_SELECTION),
  });

  return {
    data, offline, filter, setFilter, view, setView, visible, selection, setPicked, selected, folders, folderActions, drag, names,
    searchRef, actions, handlers, ...dialogs,
    retry: () => void Promise.all([data.reload(), onReconnect()]),
    toggleAll: () => setPicked(toggleAll(selection, order)),
    selectAll: () => setPicked(toggleAll(EMPTY_SELECTION, order)),
  };
}

export type PageState = ReturnType<typeof usePage>;
