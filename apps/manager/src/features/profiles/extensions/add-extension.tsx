import { FileArchive, FolderOpen, LoaderCircle, PackagePlus } from "lucide-react";
import { useI18n } from "@/i18n/i18n";
import { extensionsApi, type ExtensionSource, type PackageInfo } from "@/shared/api/extensions";
import { cn } from "@/shared/lib/cn";
import { useDroppedPaths } from "@/shared/lib/dropped-paths";
import { Button } from "@/shared/ui/button";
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
        "flex flex-col items-center gap-3 rounded-[14px] border border-dashed px-4 py-5 text-center transition-colors duration-150",
        over ? "border-brand-400 bg-brand-500/12" : "border-white/[0.14] bg-surface-2/50",
      )}
    >
      {busy ? <LoaderCircle className="size-5 animate-spin-slow text-brand-300" /> : <PackagePlus className="size-5 text-brand-300" />}
      <p className="text-[13px] text-text-2">{t(busy ? "extensions.adding" : "extensions.drop")}</p>
      <div className="flex flex-wrap items-center justify-center gap-2">
        <Button size="sm" variant="secondary" disabled={busy} onClick={() => void choose(false)}><FileArchive />{t("extensions.choose_file")}</Button>
        <Button size="sm" variant="secondary" disabled={busy} onClick={() => void choose(true)}><FolderOpen />{t("extensions.choose_folder")}</Button>
        {library.length > 0 && (
          <Select data-testid="extensions-library" aria-label={t("extensions.library")} value="" disabled={busy} className="h-8 w-52 text-[13px]"
            onChange={(event) => void onAdd([{ package: event.target.value }])}>
            <option value="" disabled>{t("extensions.library")}</option>
            {library.map((entry) => <option key={entry.package} value={entry.package}>{`${entry.name} ${entry.version}`}</option>)}
          </Select>
        )}
      </div>
    </section>
  );
}
