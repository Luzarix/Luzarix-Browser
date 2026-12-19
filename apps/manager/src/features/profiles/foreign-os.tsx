import { TriangleAlert } from "lucide-react";
import { useI18n } from "@/i18n/i18n";
import { useHostOs } from "@/shared/api/use-host-os";
import type { OsName } from "@/shared/api/types";
import { Chip } from "@/shared/ui/chip";

/** A profile of another OS than this computer's is created, but it is no full emulation: sites see the real system
 * through computation (WASM / math, the CPU), so a short "not recommended" badge says why. Nothing for the host's OS. */
export function ForeignOsNotice({ os }: { os: OsName | null | undefined }) {
  const { t } = useI18n();
  const host = useHostOs();
  if (!os || !host || os === host) return null;
  const names = { os: t(`os.${os}`), host: t(`os.${host}`) };
  return (
    <div data-testid="foreign-os" className="flex flex-col items-start gap-1">
      <Chip tone="warning">
        <TriangleAlert className="size-3.5 shrink-0" />
        {t("os.foreign_badge")}
      </Chip>
      <span className="text-[12px] text-text-3">{t("os.foreign_note", names)}</span>
    </div>
  );
}
