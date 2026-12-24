import { LoaderCircle } from "lucide-react";
import { useI18n } from "@/i18n/i18n";
import { errorText } from "@/shared/lib/error-text";
import { Button } from "@/shared/ui/button";
import { useConfirm } from "@/shared/ui/confirm-dialog";
import { Dialog } from "@/shared/ui/dialog";
import { TabList, TabPanel, Tabs } from "@/shared/ui/tabs";
import { useToast } from "@/shared/ui/toaster";
import { DataTab } from "./data-tab";
import { ExtensionsTab } from "./extensions-tab";
import { FingerprintTab } from "./fingerprint-tab";
import { OverviewTab } from "./overview-tab";
import { NetworkTab, StartTab } from "./settings-tabs";
import { useEditor, type Editor } from "./use-editor";

interface EditorDialogProps {
  /** The profile to edit; null closes the editor. */
  id: string | null;
  onClose: () => void;
}

const TABS = ["overview", "fingerprint", "network", "data", "start", "extensions"] as const;

function Body({ editor }: { editor: Editor }) {
  const { t } = useI18n();
  if (!editor.draft) {
    if (editor.error) return <p className="text-[13px] text-warning">{errorText(t, editor.error)}</p>;
    return <div className="flex justify-center py-10"><LoaderCircle className="size-5 animate-spin-slow text-text-3" /></div>;
  }
  return (
    <Tabs defaultValue="overview">
      <TabList tabs={TABS.map((tab) => ({ value: tab, label: t(`editor.tab_${tab}`) }))} />
      <TabPanel value="overview"><OverviewTab editor={editor} /></TabPanel>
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
      {editor.error && editor.draft && <p className="mr-auto self-center text-[12px] text-warning">{errorText(t, editor.error)}</p>}
      <Button variant="ghost" onClick={onClose}>{t("editor.cancel")}</Button>
      <Button data-testid="editor-save" disabled={!editor.dirty || editor.busy !== null || !editor.draft?.name.trim()} onClick={() => void save()}>
        {editor.busy === "saving" ? t("editor.saving") : t("editor.save")}
      </Button>
    </>
  );
}

/** The profile editor (plan §11.2 item 3): Overview, Fingerprint (each field generated or fixed by hand), Network,
 * Data (cookies and stored data of a running profile), Start, Extensions (changed at once). Only the changed sections
 * are saved, at the revision the editor read. */
export function EditorDialog({ id, onClose }: EditorDialogProps) {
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
      className="h-[min(760px,88vh)] w-[min(780px,94vw)]"
      footer={<Footer editor={editor} onClose={onClose} />}
    >
      <Body editor={editor} />
    </Dialog>
  );
}
