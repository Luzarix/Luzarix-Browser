import * as React from "react";
import { Folder as FolderIcon, FolderPlus, Inbox, Layers, Plus } from "lucide-react";
import { useI18n } from "@/i18n/i18n";
import { cn } from "@/shared/lib/cn";
import { Button } from "@/shared/ui/button";
import { Caption } from "@/shared/ui/card";
import { AnchoredMenu } from "@/shared/ui/menu";
import type { FolderChoice } from "../filters";
import { FolderItem, FolderPlate, Item, LINE } from "./folder-item";
import { folderKey, nameProblem, type Folder, type FolderList } from "./list";
import { folderItems } from "./menu-items";
import { NameField } from "./name-field";
import type { FolderActions } from "./use-folder-actions";

export interface FoldersPanelProps {
  list: FolderList;
  /** Whether the list was read, so that its counts are true. */
  read: boolean;
  offline: boolean;
  folder: FolderChoice;
  onFolder: (folder: FolderChoice) => void;
  /** The folder dragged profiles are above (empty: none, null: not above one); absent while nothing is dragged. */
  over?: string | null;
  actions: FolderActions;
  /** Whether any profile of a folder can be started, and stopped. */
  ableIn: (folder: string) => { start: boolean; stop: boolean };
  onNewProfile: (folder: string) => void;
  onStart: (folder: string) => void;
  onStop: (folder: string) => void;
}

/** What is typed in the panel now: the name of a new folder, or another one for `renaming`. */
type Typing = { renaming?: string } | null;

function Head({ offline, onAdd }: { offline: boolean; onAdd: () => void }) {
  const { t } = useI18n();
  return (
    <div className="flex h-7 shrink-0 items-center justify-between pr-1 pb-1 pl-1.5">
      <Caption>{t("folders.title")}</Caption>
      <button type="button" data-testid="folder-new" aria-label={t("folders.new")} title={t("folders.new")} disabled={offline} onClick={onAdd}
        className="grid size-7 cursor-pointer place-items-center rounded-full bg-brand-400/14 text-brand-200 outline-none transition-colors duration-100 hover:bg-brand-500 hover:text-white focus-visible:shadow-glow disabled:pointer-events-none disabled:opacity-45">
        <Plus className="size-4" />
      </button>
    </div>
  );
}

/** Where the first folder comes from. */
function Hint({ offline, onAdd }: { offline: boolean; onAdd: () => void }) {
  const { t } = useI18n();
  return (
    <div data-testid="folders-hint" className="mt-2 flex flex-col items-center gap-3 rounded-[14px] border border-dashed border-white/[0.13] px-3 py-4 text-center">
      <p className="text-[12px] leading-relaxed text-text-2">{t("folders.hint")}</p>
      <Button size="sm" variant="secondary" disabled={offline} onClick={onAdd}><FolderPlus />{t("folders.new_short")}</Button>
    </div>
  );
}

/** The folders themselves, one of them with a field in the place of its name while it is renamed. */
function Rows({ typing, setTyping, menu, onMenu, ...panel }: FoldersPanelProps & {
  typing: Typing; setTyping: (typing: Typing) => void; menu: string | null; onMenu: (folder: Folder, anchor: DOMRect) => void;
}) {
  const { t } = useI18n();
  const { list, folder, over, actions } = panel;
  const problemOf = (current?: string) => (name: string) => (nameProblem(name, list.folders, current) ? t("folders.taken") : null);
  const chosen = folder.kind === "folder" ? folderKey(folder.name) : null;
  const rename = (from: string, to: string) => {
    setTyping(null);
    void actions.rename(from, to).then((done) => {
      if (done && chosen === folderKey(from)) panel.onFolder({ kind: "folder", name: to });
    });
  };
  const create = (name: string) => {
    setTyping(null);
    void actions.create(name);
  };
  return (
    <>
      {typing && typing.renaming === undefined && (
        <div className={LINE}>
          <FolderPlate icon={FolderPlus} />
          <NameField label={t("folders.name")} placeholder={t("folders.new_short")} problemOf={problemOf()} onDone={create} onCancel={() => setTyping(null)} />
        </div>
      )}
      {list.folders.map((each) => {
        const { name, color, count } = each;
        if (typing?.renaming === name) {
          return (
            <div key={name} className={LINE}>
              <FolderPlate icon={FolderIcon} color={color} />
              <NameField name={name} label={t("folders.name")} problemOf={problemOf(name)} onDone={(next) => rename(name, next)} onCancel={() => setTyping(null)} />
            </div>
          );
        }
        return (
          <FolderItem key={name} label={name} color={color} count={count} active={chosen === folderKey(name)} menu={menu === name}
            drop={{ dragging: over !== undefined, over: over === name }} onClick={() => panel.onFolder({ kind: "folder", name })}
            onMenu={(anchor) => onMenu(each, anchor)} onRename={() => setTyping({ renaming: name })} onDelete={() => void remove(panel, each)} />
        );
      })}
    </>
  );
}

async function remove({ actions, folder, onFolder }: FoldersPanelProps, gone: Folder) {
  const done = await actions.remove(gone);
  if (done && folder.kind === "folder" && folderKey(folder.name) === folderKey(gone.name)) onFolder({ kind: "all" });
}

/** Folders on the left of the table: all profiles, the ones without a folder, then each folder with its count and menu.
 * Profiles are dragged onto them. */
export function FoldersPanel(props: FoldersPanelProps) {
  const { t } = useI18n();
  const { list, read, offline, folder, over, actions, onFolder } = props;
  const [typing, setTyping] = React.useState<Typing>(null);
  const [menu, setMenu] = React.useState<{ folder: Folder; anchor: DOMRect } | null>(null);
  const items = menu ? folderItems(t, menu.folder, props.ableIn(menu.folder.name), {
    onNewProfile: () => props.onNewProfile(menu.folder.name),
    onStart: () => props.onStart(menu.folder.name),
    onStop: () => props.onStop(menu.folder.name),
    onRename: () => setTyping({ renaming: menu.folder.name }),
    onColor: (color) => void actions.setColor(menu.folder.name, color),
    onDelete: () => void remove(props, menu.folder),
  }) : [];
  const dragging = over !== undefined;
  const onAdd = () => setTyping({});
  return (
    <aside aria-label={t("folders.title")} data-testid="folders"
      className={cn("flex w-[200px] shrink-0 flex-col gap-1 overflow-y-auto border-r border-white/[0.07] bg-ink/20 px-2.5 py-3.5 transition-colors duration-100 min-[1200px]:w-[228px]", dragging && "bg-brand-500/[0.07]")}>
      <Head offline={offline} onAdd={onAdd} />
      <Item icon={Layers} label={t("folders.all")} count={read ? list.total : undefined} active={folder.kind === "all"} drop={{ dragging, over: false }} onClick={() => onFolder({ kind: "all" })} />
      <Item icon={Inbox} label={t("folders.root")} count={read ? list.root : undefined} active={folder.kind === "root"} target="" drop={{ dragging, over: over === "" }} onClick={() => onFolder({ kind: "root" })} />
      {(list.folders.length > 0 || typing) && <span className="mx-1.5 my-1.5 h-px shrink-0 bg-white/[0.07]" />}
      <Rows {...props} typing={typing} setTyping={setTyping} menu={menu?.folder.name ?? null} onMenu={(each, anchor) => setMenu({ folder: each, anchor })} />
      {read && list.folders.length === 0 && !typing && <Hint offline={offline} onAdd={onAdd} />}
      <AnchoredMenu anchor={menu?.anchor ?? null} align="start" items={items} onClose={() => setMenu(null)} />
    </aside>
  );
}
