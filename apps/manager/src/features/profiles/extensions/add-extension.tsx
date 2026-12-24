import { FileArchive, FolderOpen, LoaderCircle, PackagePlus } from "lucide-react";
import { useI18n } from "@/i18n/i18n";
import { extensionsApi, type ExtensionSource, type PackageInfo } from "@/shared/api/extensions";
import { cn } from "@/shared/lib/cn";
import { useDroppedPaths } from "@/shared/lib/dropped-paths";
import { Button } from "@/shared/ui/button";
import { IconPlate } from "@/shared/ui/icon-plate";
import { Select } from "@/shared/ui/select";
import { extensionPaths } from "./sources";

interface AddExtensionProps {
  library: PackageInfo[];
  busy: boolean;
  /** Adds the extensions one after the other. */
  onAdd: (sources: ExtensionSource[]) => Promise<void>;
}

/** Where a new extension comes from: a file or a folder (chosen or dropped onto the window), or one added before. */
export function AddExtension({ library, busy, onAdd }: AddExtensionProps) {
  const { t } = useI18n();
  const over = useDroppedPaths((paths) => {
    const found = extensionPaths(paths);
    if (found.length > 0 && !busy) void onAdd(found.map((path) => ({ path })));
  });
  const choose = async (folder: boolean) => {
    const path = await extensionsApi.choose(folder, t("extensions.choose_title"));
    if (path) await onAdd([{ path }]);
  };
  return (
    <section
      data-testid="extensions-add"
      className={cn(
        "flex flex-col items-center gap-3 rounded-[14px] border border-dashed px-4 py-5 text-center transition-colors duration-100",
        over ? "border-brand-400 bg-brand-500/12" : "border-brand-200/25 bg-ink/25",
      )}
    >
      <IconPlate size="md">{busy ? <LoaderCircle className="animate-spin-slow" /> : <PackagePlus />}</IconPlate>
      <p className="text-[13px] text-text-2">{t(busy ? "extensions.adding" : "extensions.drop")}</p>
      <div className="flex flex-wrap items-center justify-center gap-2">
        <Button size="sm" variant="secondary" disabled={busy} onClick={() => void choose(false)}><FileArchive />{t("extensions.choose_file")}</Button>
        <Button size="sm" variant="secondary" disabled={busy} onClick={() => void choose(true)}><FolderOpen />{t("extensions.choose_folder")}</Button>
        {library.length > 0 && (
          <Select testId="extensions-library" aria-label={t("extensions.library")} value="" placeholder={t("extensions.library")} disabled={busy} className="h-8 w-52 rounded-full text-[13px]"
            choices={library.map((entry) => ({ value: entry.package, label: entry.name, note: entry.version }))} onChange={(chosen) => void onAdd([{ package: chosen }])} />
        )}
      </div>
    </section>
  );
}
