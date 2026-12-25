import { useI18n } from "@/i18n/i18n";
import type { ProfileInfo } from "@/shared/api/types";
import { Card } from "@/shared/ui/card";
import { Chip } from "@/shared/ui/chip";

/** How an imported profile compared with the sender's at its first start here; nothing for other profiles. */
export function ContinuityCard({ report }: { report: ProfileInfo["continuity"] }) {
  const { t } = useI18n();
  if (!report) return null;
  const { differences } = report;
  return (
    <Card flat testId="editor-continuity" title={t("continuity.title")}
      note={<Chip tone={differences.length === 0 ? "success" : "warning"}>{t(differences.length === 0 ? "continuity.complete" : "continuity.differs")}</Chip>}>
      {differences.map((difference, index) => (
        <p key={index} className="text-[12px] text-warning">{t(difference.message_key, difference.args)}</p>
      ))}
    </Card>
  );
}
