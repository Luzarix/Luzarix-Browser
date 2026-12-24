import { Puzzle, X } from "lucide-react";
import { useI18n } from "@/i18n/i18n";
import { Button } from "@/shared/ui/button";
import { AddExtension } from "../extensions/add-extension";
import { withSources, type Chosen } from "../extensions/sources";
import { useLibrary } from "../extensions/use-add";

function Row({ extension, onRemove }: { extension: Chosen; onRemove: () => void }) {
  const { t } = useI18n();
  return (
    <li className="flex items-center gap-3 px-3.5 py-2.5 text-[13px]">
      <span className="grid size-9 shrink-0 place-items-center rounded-[10px] border border-brand-200/20 bg-white/[0.08]">
        {extension.icon ? <img src={extension.icon} alt="" className="size-6 object-contain" /> : <Puzzle className="size-4 text-brand-300" />}
      </span>
      <span className="min-w-0 flex-1">
        <span className="block truncate font-medium">{extension.name}</span>
        <span className="block truncate text-[12px] text-text-3" title={extension.note}>{extension.note}</span>
      </span>
      <Button size="icon-sm" variant="ghost" aria-label={t("extensions.remove")} title={t("extensions.remove")} onClick={onRemove}><X /></Button>
    </li>
  );
}

/** The extensions a new profile gets: chosen now, installed as soon as it exists. */
export function ChosenExtensionsTab({ chosen, onChange }: { chosen: Chosen[]; onChange: (chosen: Chosen[]) => void }) {
  const { t } = useI18n();
  const { library } = useLibrary();
  return (
    <div className="flex flex-col gap-4">
      <AddExtension library={library} busy={false} onAdd={(sources) => Promise.resolve(onChange(withSources(chosen, sources, library)))} />
      {chosen.length > 0 && (
        <ul data-testid="chosen-extensions" className="flex flex-col divide-y divide-white/[0.08] rounded-[14px] border border-brand-200/18 bg-white/[0.05]">
          {chosen.map((each) => <Row key={each.key} extension={each} onRemove={() => onChange(chosen.filter(({ key }) => key !== each.key))} />)}
        </ul>
      )}
      <p className="text-[12px] text-text-3">{t("create.extensions_hint")}</p>
    </div>
  );
}
