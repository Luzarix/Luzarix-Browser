import { useI18n } from "@/i18n/i18n";
import type { ProfileInfo } from "@/shared/api/types";
import { Chip } from "@/shared/ui/chip";

/** How an imported profile compared with the sender's at its first start here; nothing for other profiles. */
export function ContinuityCard({ report }: { report: ProfileInfo["continuity"] }) {
  const { t } = useI18n();
  if (!report) return null;
  const { differences } = report;
  return (
    <section data-testid="editor-continuity" className="flex flex-col gap-2 rounded-[14px] border border-white/[0.07] bg-surface-2/50 p-4">
      <header className="flex flex-wrap items-center gap-2">
        <span className="text-[13px] font-medium">{t("continuity.title")}</span>
        <Chip tone={differences.length === 0 ? "success" : "warning"}>
          {t(differences.length === 0 ? "continuity.complete" : "continuity.differs")}
        </Chip>
      </header>
      {differences.map((difference, index) => (
        <p key={index} className="text-[12px] text-warning">{t(difference.message_key, difference.args)}</p>
      ))}
    </section>
  );
}
