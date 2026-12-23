import * as React from "react";
import { CircleAlert, Info, Lock, LockOpen, TriangleAlert } from "lucide-react";
import { useI18n } from "@/i18n/i18n";
import { editorApi } from "@/shared/api/editor";
import type { Catalog, Finding, OsName } from "@/shared/api/types";
import { cn } from "@/shared/lib/cn";
import { Tooltip } from "@/shared/ui/tooltip";
import { FieldInput, TimezoneList } from "./field-input";
import { ForeignOsNotice } from "../foreign-os";
import { GROUPS, needsStopped, type FieldDef } from "./fields";
import { findingsAt, getAt, isLocked } from "./paths";
import type { Editor } from "./use-editor";

const LEVEL_ICON = { error: CircleAlert, warning: TriangleAlert, info: Info } as const;
const LEVEL_TONE = { error: "text-danger", warning: "text-warning", info: "text-text-2" } as const;

const NO_CATALOG: Catalog = { sets: [], keyboards: [] };

/** The catalogue of an OS, read once per OS while the tab is open. */
function useCatalog(os: OsName | undefined): Catalog {
  const [catalog, setCatalog] = React.useState<(Catalog & { os: OsName }) | null>(null);
  React.useEffect(() => {
    if (!os) return;
    let live = true;
    editorApi.catalog(os).then(
      (read) => {
        if (live) setCatalog({ os, ...read });
      },
      () => undefined,
    );
    return () => {
      live = false;
    };
  }, [os]);
  return catalog && catalog.os === os ? catalog : NO_CATALOG;
}

export function FindingLines({ findings }: { findings: Finding[] }) {
  const { t } = useI18n();
  return findings.map((finding, index) => {
    const Icon = LEVEL_ICON[finding.level];
    return (
      <p key={index} className={cn("flex gap-1.5 text-[12px]", LEVEL_TONE[finding.level])}>
        <Icon className="mt-px size-3.5 shrink-0" />
        <span>{t(finding.message_key, finding.args)}</span>
      </p>
    );
  });
}

function LockButton({ locked, disabled, onToggle }: { locked: boolean; disabled: boolean; onToggle: () => void }) {
  const { t } = useI18n();
  const Icon = locked ? Lock : LockOpen;
  return (
    <Tooltip label={locked ? t("editor.locked") : t("editor.auto")}>
      <button
        type="button"
        aria-pressed={locked}
        aria-label={locked ? t("editor.unlock") : t("editor.lock")}
        disabled={disabled}
        onClick={onToggle}
        className={cn("rounded-md p-1.5 transition-colors disabled:opacity-40",
          locked ? "text-brand-300 hover:bg-brand-500/15" : "text-text-3 hover:bg-white/[0.06] hover:text-text-2")}
      >
        <Icon className="size-3.5" />
      </button>
    </Tooltip>
  );
}

function FieldRow({ field, editor, catalog }: { field: FieldDef; editor: Editor; catalog: Catalog }) {
  const { t } = useI18n();
  const draft = editor.draft;
  if (!draft) return null;
  const frozen = editor.running && needsStopped(field.path);
  const locked = isLocked(draft.locks ?? [], field.path);
  const change = (value: unknown) =>
    field.path === "device.os.name" ? void editor.regenerate(value as OsName) : editor.edit(field.path, value);
  return (
    <div data-field={field.path} className="grid grid-cols-[150px_1fr_28px] items-center gap-x-3 gap-y-1 py-1.5">
      <span className={cn("text-[13px]", locked ? "text-foreground" : "text-text-2")}>{t(`field.${field.id}`)}</span>
      <FieldInput field={field} value={getAt(draft, field.path)} disabled={frozen || editor.busy !== null} catalog={catalog}
        resolved={field.kind === "geolocation" ? editor.info?.state.resolved?.geolocation : undefined} onChange={change} />
      <LockButton locked={locked} disabled={frozen} onToggle={() => editor.toggleLock(field.path)} />
      <div className="col-start-2 col-end-4 flex flex-col gap-0.5 empty:hidden">
        <FindingLines findings={findingsAt(editor.report?.findings ?? [], field.path)} />
      </div>
    </div>
  );
}

/** Every field of the model and the place, in groups; each field generated ("auto") or fixed by hand,
 * with the validator's findings under it. */
export function FingerprintTab({ editor }: { editor: Editor }) {
  const { t } = useI18n();
  const catalog = useCatalog(editor.draft?.device.os.name);
  return (
    <div className="flex flex-col gap-5">
      <p className="text-[12px] text-text-3">{editor.running ? t("editor.running_note") : t("editor.lock_note")}</p>
      {GROUPS.map((group) => (
        <section key={group.id} className="flex flex-col">
          <h4 className="mb-1 text-[11px] font-semibold tracking-[0.08em] text-text-3 uppercase">{t(`group.${group.id}`)}</h4>
          {group.id === "system" && <ForeignOsNotice os={editor.draft?.device.os.name} />}
          {group.fields.map((field) => <FieldRow key={field.path} field={field} editor={editor} catalog={catalog} />)}
        </section>
      ))}
      <TimezoneList />
    </div>
  );
}
