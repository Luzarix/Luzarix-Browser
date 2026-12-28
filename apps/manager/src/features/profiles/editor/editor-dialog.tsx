import * as React from "react";
import { Cookie, Fingerprint, LayoutDashboard, LoaderCircle, Network, Play, Puzzle } from "lucide-react";
import { useI18n } from "@/i18n/i18n";
import { ErrorLine } from "@/shared/ui/error-line";
import { Button } from "@/shared/ui/button";
import { useConfirm } from "@/shared/ui/confirm-dialog";
import { Dialog } from "@/shared/ui/dialog";
import { TabPanel, Tabs } from "@/shared/ui/tabs";
import { useToast } from "@/shared/ui/toaster";
import { DataTab } from "./data-tab";
import { ExtensionsTab } from "./extensions-tab";
import { FingerprintTab } from "./fingerprint-tab";
import type { Folder } from "../folders/list";
import { OverviewTab } from "./overview-tab";
import { NetworkTab, StartTab } from "./settings-tabs";
import { useEditor, type Editor } from "./use-editor";

interface EditorDialogProps {
  /** The profile to edit; null closes the editor. */
  id: string | null;
  folders: Folder[];
  onClose: () => void;
}

const TABS = [
  { value: "overview", icon: LayoutDashboard },
  { value: "fingerprint", icon: Fingerprint },
  { value: "network", icon: Network },
  { value: "data", icon: Cookie },
  { value: "start", icon: Play },
  { value: "extensions", icon: Puzzle },
];

function Body({ editor, folders }: { editor: Editor; folders: Folder[] }) {
  const { t } = useI18n();
  const [tab, setTab] = React.useState("overview");
  if (!editor.draft) {
    if (editor.error) return <ErrorLine error={editor.error} className="text-[13px]" />;
    return <div className="flex justify-center py-10"><LoaderCircle className="size-5 animate-spin-slow text-text-3" /></div>;
  }
  return (
    <Tabs value={tab} onValue={setTab} tabs={TABS.map((each) => ({ ...each, label: t(`editor.tab_${each.value}`) }))} className="flex-1">
      <TabPanel value="overview"><OverviewTab editor={editor} folders={folders} /></TabPanel>
      <TabPanel value="fingerprint"><FingerprintTab editor={editor} /></TabPanel>
      <TabPanel value="network"><NetworkTab editor={editor} /></TabPanel>
      <TabPanel value="data"><DataTab editor={editor} /></TabPanel>
      <TabPanel value="start"><StartTab editor={editor} /></TabPanel>
      <TabPanel value="extensions"><ExtensionsTab editor={editor} /></TabPanel>
    </Tabs>
  );
}

function Footer({ editor, onClose }: { editor: Editor; onClose: () => void }) {
  const { t } = useI18n();
  const toast = useToast();
  const save = async () => {
    if (await editor.save()) {
      toast(t("editor.saved"));
      onClose();
    }
  };
  return (
    <>
      {editor.error && editor.draft && <ErrorLine error={editor.error} className="mr-auto" />}
      <Button variant="ghost" onClick={onClose}>{t("editor.cancel")}</Button>
      <Button data-testid="editor-save" disabled={!editor.dirty || editor.busy !== null || !editor.draft?.name.trim()} onClick={() => void save()}>
        {editor.busy === "saving" ? t("editor.saving") : t("editor.save")}
      </Button>
    </>
  );
}

/** The profile editor: Overview, Fingerprint (each field generated or fixed by hand), Network,
 * Data (cookies and stored data of a running profile), Start, Extensions (changed at once). Only the changed sections
 * are saved, at the revision the editor read. */
export function EditorDialog({ id, folders, onClose }: EditorDialogProps) {
  const { t } = useI18n();
  const confirm = useConfirm();
  const editor = useEditor(id);
  const close = async () => {
    if (editor.dirty && !(await confirm({ title: t("editor.discard_title"), text: t("editor.discard_text"), confirm: t("editor.discard"), danger: true }))) {
      return;
    }
    onClose();
  };
  return (
    <Dialog
      open={id !== null}
      onOpenChange={(open) => !open && void close()}
      title={editor.draft?.name ?? t("editor.title")}
      description={editor.running ? t("editor.running_title") : t("editor.description")}
      className="h-[min(760px,88vh)] w-[min(820px,94vw)]"
      bodyClassName="flex flex-col overflow-hidden pb-0"
      icon={Fingerprint}
      footer={<Footer editor={editor} onClose={onClose} />}
    >
      <Body editor={editor} folders={folders} />
    </Dialog>
  );
}
