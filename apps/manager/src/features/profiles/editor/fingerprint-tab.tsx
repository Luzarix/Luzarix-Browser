import * as React from "react";
import { CircleAlert, Info, TriangleAlert } from "lucide-react";
import { useI18n } from "@/i18n/i18n";
import { editorApi } from "@/shared/api/editor";
import type { Catalog, Finding, OsName } from "@/shared/api/types";
import { cn } from "@/shared/lib/cn";
import { Caption } from "@/shared/ui/card";
import { LockButton } from "../lock-button";
import { FieldInput } from "./field-input";
import { ForeignOsNotice } from "../foreign-os";
import { GROUPS, needsStopped, type FieldDef } from "./fields";
import { findingsAt, getAt, isLocked } from "./paths";
import type { FieldsEditor } from "./use-editor";

const LEVEL_ICON = { error: CircleAlert, warning: TriangleAlert, info: Info } as const;
const LEVEL_TONE = { error: "text-danger", warning: "text-warning", info: "text-text-2" } as const;

const NO_CATALOG: Catalog = { sets: [], keyboards: [], classes: [] };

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

function FieldRow({ field, editor, catalog }: { field: FieldDef; editor: FieldsEditor; catalog: Catalog }) {
  const { t } = useI18n();
  const draft = editor.draft;
  if (!draft) return null;
  const frozen = editor.running && needsStopped(field.path);
  const locked = isLocked(draft.locks ?? [], field.path);
  const change = (value: unknown) =>
    field.path === "device.os.name" ? void editor.regenerate(value as OsName) : editor.edit(field.path, value);
  return (
    <div data-field={field.path} className="grid grid-cols-[150px_1fr_28px] items-center gap-x-3 gap-y-1 py-1.5">
      <span className={cn("text-[13px]", locked ? "font-medium text-foreground" : "text-soft")}>{t(`field.${field.id}`)}</span>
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
export function FingerprintTab({ editor }: { editor: FieldsEditor }) {
  const { t } = useI18n();
  const os = editor.draft?.device?.os.name;
  const catalog = useCatalog(os);
  return (
    <div className="flex flex-col gap-3">
      <p className="text-[12px] text-text-3">{editor.running ? t("editor.running_note") : t("editor.lock_note")}</p>
      {GROUPS.map((group) => (
        <section key={group.id} className="lx-group flex flex-col px-4 py-3">
          <Caption className="mb-1.5">{t(`group.${group.id}`)}</Caption>
          {group.id === "system" && <ForeignOsNotice os={os} />}
          {group.fields.map((field) => <FieldRow key={field.path} field={field} editor={editor} catalog={catalog} />)}
        </section>
      ))}
    </div>
  );
}
