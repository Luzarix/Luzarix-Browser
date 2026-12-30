import * as React from "react";
import { Fingerprint, LoaderCircle, Network, Play, Plus, Puzzle, SlidersHorizontal } from "lucide-react";
import { useI18n } from "@/i18n/i18n";
import type { Draft, ProxyInfo } from "@/shared/api/types";
import { Button } from "@/shared/ui/button";
import { Dialog } from "@/shared/ui/dialog";
import { Segmented } from "@/shared/ui/segmented";
import { TabPanel, Tabs } from "@/shared/ui/tabs";
import { FingerprintTab } from "../editor/fingerprint-tab";
import { NetworkFields, StartTab } from "../editor/settings-tabs";
import type { Chosen } from "../extensions/sources";
import { useInstall } from "../extensions/use-add";
import type { Folder } from "../folders/list";
import { nextName } from "../names";
import { ChosenExtensionsTab } from "./extensions-tab";
import { FingerprintPreview } from "./fingerprint-preview";
import { buildDraft, emptyForm, fingerprintRequest, problem, proxyOf, type Form, type Mode } from "./form";
import { MainTab } from "./main-tab";
import { useMaking } from "./use-making";
import { WayField } from "./way-field";

interface CreateDialogProps {
  open: boolean;
  onOpenChange: (open: boolean) => void;
  names: string[];
  folders: Folder[];
  folder?: string;
  proxies: ProxyInfo[];
  /** Makes the profiles; the names of those made. */
  onCreate: (draft: Draft) => Promise<string[]>;
}

/** Everything chosen in the dialog, fresh each time it opens (adjusted during render, not in an effect); the mode is
 * kept. */
function useChoices(open: boolean, names: string[], folder: string | undefined) {
  const { t } = useI18n();
  const [form, setForm] = React.useState<Form>(() => emptyForm("", ""));
  const [extensions, setExtensions] = React.useState<Chosen[]>([]);
  const [wasOpen, setWasOpen] = React.useState(false);
  if (open !== wasOpen) {
    setWasOpen(open);
    if (open) {
      setForm({ ...emptyForm(nextName(t("create.default_name"), names), folder ?? ""), mode: form.mode });
      setExtensions([]);
    }
  }
  const change = React.useCallback((patch: Partial<Form>) => setForm((current) => ({ ...current, ...patch })), []);
  const { os, kind, country, likeHost, routeSource, savedProxy } = form;
  const request = React.useMemo(
    () => fingerprintRequest({ os, kind, country, likeHost, routeSource, savedProxy }),
    [os, kind, country, likeHost, routeSource, savedProxy],
  );
  const profile = useMaking({ request, open, models: form.mode === "single", onOs: (next) => change({ os: next }) });
  return { form, change, extensions, setExtensions, profile };
}

type Choices = ReturnType<typeof useChoices>;

const ICONS: Record<string, React.ComponentType> = { main: SlidersHorizontal, fingerprint: Fingerprint, network: Network, start: Play, extensions: Puzzle };

const TABS: Record<Mode, string[]> = {
  single: ["main", "fingerprint", "network", "start", "extensions"],
  bulk: ["main", "network", "start", "extensions"],
};

/** The tabs of the editor over a profile that does not exist yet, after the one with what every profile needs. */
function Settings({ choices, folders, proxies, onSubmit }: { choices: Choices; folders: Folder[]; proxies: ProxyInfo[]; onSubmit: () => void }) {
  const { t, tp } = useI18n();
  const { form, change, profile, extensions, setExtensions } = choices;
  const [tab, setTab] = React.useState("main");
  const tabs = TABS[form.mode];
  return (
    <Tabs value={tabs.includes(tab) ? tab : "main"} onValue={setTab}
      tabs={tabs.map((name) => ({ value: name, label: t(`editor.tab_${name}`), icon: ICONS[name], count: name === "extensions" ? extensions.length : undefined }))}>
      <TabPanel value="main"><MainTab form={form} onChange={change} folders={folders} proxies={proxies} onSubmit={onSubmit} /></TabPanel>
      <TabPanel value="fingerprint"><FingerprintTab editor={profile} /></TabPanel>
      <TabPanel value="network">
        <div className="flex flex-col gap-4">
          <WayField form={form} onChange={change} proxies={proxies} />
          <NetworkFields editor={profile} way={form.routeSource === "tor" ? { tor: form.tor } : { proxy: proxyOf(form) }} />
        </div>
      </TabPanel>
      <TabPanel value="start"><StartTab editor={profile} /></TabPanel>
      <TabPanel value="extensions">
        {form.mode === "bulk" && <p className="mb-3 text-[12px] text-text-3">{tp("extensions.dialog_text", form.count)}</p>}
        <ChosenExtensionsTab chosen={extensions} onChange={setExtensions} />
      </TabPanel>
    </Tabs>
  );
}

/** Makes the profiles, then gives them the chosen extensions. */
function useSubmit({ names, onCreate, onOpenChange }: CreateDialogProps, choices: Choices, blocked: boolean) {
  const install = useInstall();
  const [busy, setBusy] = React.useState(false);
  const { form, profile, extensions } = choices;
  const make = async () => {
    const made = await onCreate(buildDraft(form, names, profile.draft));
    if (made.length > 0 && extensions.length > 0) await install(made, extensions.map((each) => each.source));
    return made.length > 0;
  };
  const submit = async () => {
    if (blocked || busy) return;
    // Many profiles are made in the background: the progress shows above the table.
    if (form.mode === "bulk") onOpenChange(false);
    else setBusy(true);
    const made = await make();
    setBusy(false);
    if (made) onOpenChange(false);
  };
  return { busy, submit };
}

function Footer({ blocked, busy, onCancel, onSubmit }: { blocked: string | null; busy: boolean; onCancel: () => void; onSubmit: () => void }) {
  const { t } = useI18n();
  return (
    <>
      {blocked && blocked !== "create.name" && <span className="mr-auto self-center text-[12px] text-text-2">{t(blocked)}</span>}
      <Button variant="ghost" onClick={onCancel}>{t("confirm.cancel")}</Button>
      <Button data-testid="create-submit" disabled={blocked !== null || busy} onClick={onSubmit}>
        {busy && <LoaderCircle className="animate-spin-slow" />}
        {t("create.submit")}
      </Button>
    </>
  );
}

/** New profiles in two modes: one with every setting of the editor and its fingerprint shown beside them, or many at
 * once, each with its own fingerprint and the same other settings. */
export function CreateDialog(props: CreateDialogProps) {
  const { open, onOpenChange, names, folders, folder, proxies } = props;
  const { t } = useI18n();
  const choices = useChoices(open, names, folder);
  const { form, change, profile } = choices;
  const single = form.mode === "single";
  const blocked = problem(form, profile.ready);
  const { busy, submit } = useSubmit(props, choices, blocked !== null);
  const modes: { value: Mode; label: string }[] = [
    { value: "single", label: t("create.mode_single") },
    { value: "bulk", label: t("create.mode_bulk") },
  ];
  return (
    <Dialog open={open} onOpenChange={onOpenChange} icon={Plus} title={t("create.title")} description={t(single ? "create.lead_single" : "create.lead_bulk")}
      aside={<Segmented compact testId="create-mode" value={form.mode} options={modes} onChange={(mode) => change({ mode })} />}
      footer={<Footer blocked={blocked} busy={busy} onCancel={() => onOpenChange(false)} onSubmit={() => void submit()} />}
      className={single ? "h-[min(780px,92vh)] w-[min(980px,95vw)]" : "h-[min(780px,92vh)] w-[min(740px,94vw)]"} bodyClassName="flex overflow-hidden pb-0">
      <div className={single ? "grid min-h-0 flex-1 grid-cols-[minmax(0,1fr)_330px] grid-rows-[minmax(0,1fr)] gap-5" : "grid min-h-0 flex-1 grid-rows-[minmax(0,1fr)]"}>
        <Settings choices={choices} folders={folders} proxies={proxies} onSubmit={() => void submit()} />
        {single && <FingerprintPreview profile={profile} />}
      </div>
    </Dialog>
  );
}
