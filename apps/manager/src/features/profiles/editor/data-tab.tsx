import * as React from "react";
import { Download, FileUp, Trash2 } from "lucide-react";
import { useI18n } from "@/i18n/i18n";
import { cn } from "@/shared/lib/cn";
import { errorText } from "@/shared/lib/error-text";
import { Button } from "@/shared/ui/button";
import { Checkbox } from "@/shared/ui/checkbox";
import { Chip } from "@/shared/ui/chip";
import { useConfirm } from "@/shared/ui/confirm-dialog";
import { controlClass } from "@/shared/ui/input";
import { useToast } from "@/shared/ui/toaster";
import { CLEAR_GROUPS, type ClearGroup } from "./cookie-text";
import type { Editor } from "./use-editor";
import { useData, type DataActions } from "./use-data";

const CARD = "flex flex-col gap-3 rounded-[14px] border border-white/[0.07] bg-surface-2/50 p-4";
const GROUPS = Object.keys(CLEAR_GROUPS) as ClearGroup[];

function CookiesCard({ data }: { data: DataActions }) {
  const { t, tp } = useI18n();
  const toast = useToast();
  const [text, setText] = React.useState("");
  const importText = async () => {
    const stored = await data.importText(text);
    if (stored === null) return;
    toast(tp("data.imported", stored));
    setText("");
  };
  const exportTo = async (format: "json" | "netscape") => {
    const path = await data.exportTo(format);
    if (path) toast(t("data.exported", { path }));
  };
  return (
    <section className={CARD}>
      <header className="flex items-center gap-2">
        <h4 className="text-[13px] font-semibold">{t("data.cookies")}</h4>
        {data.count !== null && <Chip data-testid="data-count">{tp("data.count", data.count)}</Chip>}
      </header>
      <textarea data-testid="data-text" value={text} rows={4} placeholder={t("data.paste")} onChange={(event) => setText(event.target.value)}
        className={cn(controlClass, "h-auto min-h-24 py-2 font-mono text-[12px]")} />
      <div className="flex flex-wrap items-center gap-2">
        <label className="inline-flex h-8 cursor-pointer items-center gap-1.5 rounded-[10px] border border-line px-3 text-[13px] hover:border-white/20">
          <FileUp className="size-4" />
          {t("data.choose_file")}
          <input type="file" accept=".json,.txt" className="hidden" onChange={(event) => void event.target.files?.[0]?.text().then(setText)} />
        </label>
        <Button data-testid="data-import" size="sm" className="h-8" disabled={!text.trim() || data.busy !== null} onClick={() => void importText()}>
          {data.busy === "importing" ? t("data.importing") : t("data.import")}
        </Button>
        <span className="ml-auto" />
        <Button data-testid="data-export-json" size="sm" variant="secondary" className="h-8" disabled={data.busy !== null} onClick={() => void exportTo("json")}>
          <Download />JSON
        </Button>
        <Button size="sm" variant="secondary" className="h-8" disabled={data.busy !== null} onClick={() => void exportTo("netscape")}>
          <Download />cookies.txt
        </Button>
      </div>
      <p className="text-[12px] text-text-3">{t("data.formats")}</p>
    </section>
  );
}

function ClearCard({ data }: { data: DataActions }) {
  const { t } = useI18n();
  const toast = useToast();
  const confirm = useConfirm();
  const [picked, setPicked] = React.useState<ClearGroup[]>([]);
  const toggle = (group: ClearGroup) =>
    setPicked((list) => (list.includes(group) ? list.filter((item) => item !== group) : [...list, group]));
  const clear = async () => {
    if (!(await confirm({ title: t("data.clear_title"), text: t("data.clear_text"), confirm: t("data.clear"), danger: true }))) return;
    if (await data.clear(picked)) {
      toast(t("data.cleared"));
      setPicked([]);
    }
  };
  return (
    <section className={CARD}>
      <h4 className="text-[13px] font-semibold">{t("data.clear_heading")}</h4>
      <div className="grid grid-cols-2 gap-2">
        {GROUPS.map((group) => (
          <div key={group} className="flex items-center gap-2 text-[13px]">
            <Checkbox checked={picked.includes(group)} label={t(`data.group_${group}`)} onToggle={() => toggle(group)} />
            <span>{t(`data.group_${group}`)}</span>
          </div>
        ))}
      </div>
      <Button data-testid="data-clear" size="sm" variant="secondary" className="h-8 self-start" disabled={!picked.length || data.busy !== null} onClick={() => void clear()}>
        <Trash2 />
        {data.busy === "clearing" ? t("data.clearing") : t("data.clear")}
      </Button>
    </section>
  );
}

function Running({ id, name }: { id: string; name: string }) {
  const { t } = useI18n();
  const data = useData(id, name);
  return (
    <div className="flex flex-col gap-4">
      <CookiesCard data={data} />
      <ClearCard data={data} />
      {data.error && <p className="text-[12px] text-warning">{errorText(t, data.error)}</p>}
    </div>
  );
}

/** The running profile's cookies (import, export) and stored data (clear); a stopped profile shows how to start. */
export function DataTab({ editor }: { editor: Editor }) {
  const { t } = useI18n();
  const profile = editor.info?.profile;
  if (!profile) return null;
  if (!editor.running) return <p className="py-6 text-center text-[13px] text-text-3">{t("data.stopped")}</p>;
  return <Running id={profile.id} name={profile.name} />;
}
