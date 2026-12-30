import { AppWindow, FileInput, FolderOpen, Plus, SearchX } from "lucide-react";
import { useI18n } from "@/i18n/i18n";
import { liveApi } from "@/shared/api/live";
import type { PageLink } from "@/shared/lib/use-reconnect";
import { Button } from "@/shared/ui/button";
import { EmptyState, LoadingState } from "@/shared/ui/empty-state";
import { FailedState } from "@/shared/ui/failed-state";
import { BulkBar } from "./bulk-bar";
import { CreateDialog } from "./create/create-dialog";
import { CheckDialog } from "./check/check-dialog";
import { EditorDialog } from "./editor/editor-dialog";
import { ExtensionDialog } from "./extensions/extension-dialog";
import { isNarrowed, NO_FILTER } from "./filters";
import { MoveMenus, PageFolders, useMoves } from "./folders/page-folders";
import { OperationsStrip } from "./operations/operations-strip";
import { OperationsProvider } from "./operations/use-operations";
import { RouteDialog } from "./route/route-dialog";
import { RowMenu } from "./row-menu";
import { ScreensGrid } from "./screens/screens-grid";
import { EMPTY_SELECTION } from "./selection";
import { ProfileTable } from "./table";
import { Toolbar } from "./toolbar";
import { ExportDialog } from "./transfer/export-dialog";
import { ImportDialog } from "./transfer/import-dialog";
import { useContinuityNotice } from "./transfer/use-continuity";
import { useDroppedTransferFile, useOpenedTransferFile } from "./transfer/use-import";
import { usePage, type PageState } from "./use-page";

/** What the table area shows: the table, or the one state that explains why there is none. */
function Content({ page }: { page: PageState }) {
  const { t } = useI18n();
  const { data, visible } = page;
  if (data.loading) return <LoadingState text={t("profiles.loading")} />;
  if (data.error && data.rows.length === 0) return <FailedState error={data.error} onRetry={page.retry} />;
  if (data.rows.length === 0) {
    const create = (
      <>
        <Button variant="secondary" disabled={page.offline} onClick={() => page.setImporting("")}><FileInput />{t("profiles.import")}</Button>
        <Button disabled={page.offline} onClick={() => page.setCreating(true)}><Plus />{t("empty.none_action")}</Button>
      </>
    );
    return <EmptyState icon={AppWindow} title={t("empty.none_title")} text={t("empty.none_text")} action={create} />;
  }
  if (visible.length === 0 && page.filter.folder.kind === "folder" && !isNarrowed(page.filter)) {
    const create = <Button disabled={page.offline} onClick={() => page.setCreating(true)}><Plus />{t("folders.new_profile")}</Button>;
    return <EmptyState icon={FolderOpen} title={t("folders.empty_title")} text={t("folders.empty_text")} action={create} />;
  }
  if (visible.length === 0) {
    const reset = <Button variant="secondary" onClick={() => page.setFilter({ ...NO_FILTER, folder: page.filter.folder })}>{t("empty.filtered_action")}</Button>;
    return <EmptyState icon={SearchX} title={t("empty.filtered_title")} text={t("empty.filtered_text")} action={reset} />;
  }
  if (page.view === "screens") {
    return <ScreensGrid rows={visible} handlers={page.handlers} onLive={(row) => void liveApi.open(row.id, row.name)} />;
  }
  return <ProfileTable rows={visible} proxies={data.proxies} selection={page.selection} handlers={page.handlers} onToggleAll={page.toggleAll} />;
}

function Dialogs({ page }: { page: PageState }) {
  const folder = page.filter.folder.kind === "folder" ? page.filter.folder.name : undefined;
  const moves = useMoves(page);
  return (
    <>
      <CreateDialog
        open={page.creating}
        onOpenChange={page.setCreating}
        names={page.names}
        folders={page.folders.folders}
        folder={folder}
        proxies={[...page.data.proxies.values()]}
        onCreate={page.actions.create}
      />
      <EditorDialog id={page.editing} folders={page.folders.folders} onClose={() => page.setEditing(null)} />
      <CheckDialog id={page.checking} onClose={() => page.setChecking(null)} />
      <ExportDialog rows={page.exporting && page.exporting.flatMap((id) => page.data.byId.get(id) ?? [])} onClose={() => page.setExporting(null)} />
      <ImportDialog path={page.importing} onClose={() => page.setImporting(null)} />
      <RouteDialog ids={page.assigning} proxies={[...page.data.proxies.values()]} onClose={() => page.setAssigning(null)} onAssign={page.actions.assignRoute} />
      <ExtensionDialog ids={page.extending} onClose={() => page.setExtending(null)} />
      <MoveMenus page={page} />
      <RowMenu
        open={page.menu}
        onClose={() => page.setMenu(null)}
        onEdit={(id) => page.setEditing(id)}
        onLive={(row) => void liveApi.open(row.id, row.name)}
        onCheck={(id) => page.setChecking(id)}
        onChangeExit={(id) => void page.actions.changeExit([id])}
        onTransfer={(id) => page.setExporting([id])}
        onCopy={(row) => void page.actions.copy(row)}
        moves={(row) => moves([row.id])}
        onDelete={(id) => void page.actions.remove([id])}
      />
    </>
  );
}

/** The main screen: folders, the profile table, and the actions of the selected profiles. */
export function ProfilesPage(link: PageLink) {
  return (
    <OperationsProvider>
      <ProfilesScreen {...link} />
    </OperationsProvider>
  );
}

function ProfilesScreen(link: PageLink) {
  const page = usePage(link);
  const { selected, actions } = page;
  useDroppedTransferFile(page.setImporting);
  useOpenedTransferFile(page.setImporting);
  useContinuityNotice(page.data.rows);
  return (
    <div className="flex h-full">
      <PageFolders page={page} />
      <section className="relative flex min-w-0 flex-1 flex-col">
        <Toolbar
          view={page.view}
          onView={page.setView}
          filter={page.filter}
          onFilter={page.setFilter}
          shown={page.visible.length}
          total={page.data.rows.length}
          read={page.data.read}
          offline={page.offline}
          searchRef={page.searchRef}
          onCreate={() => page.setCreating(true)}
          onImport={() => page.setImporting("")}
        />
        <OperationsStrip />
        <div className="relative min-h-0 flex-1 border-t border-line" onPointerDown={page.drag.begin}>
          <Content page={page} />
        </div>
        <BulkBar
          count={selected.length}
          shown={page.visible.length}
          onAll={page.selectAll}
          onStart={() => void actions.start(selected)}
          onStop={() => void actions.stop(selected)}
          onMove={page.setMoveMenu}
          onRoute={() => page.setAssigning(selected)}
          onTransfer={() => page.setExporting(selected)}
          onExtension={() => page.setExtending(selected)}
          onDelete={() => void actions.remove(selected)}
          onClear={() => page.setPicked(EMPTY_SELECTION)}
        />
      </section>
      <Dialogs page={page} />
    </div>
  );
}
