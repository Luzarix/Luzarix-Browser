import * as React from "react";
import { Info } from "lucide-react";
import { useI18n } from "@/i18n/i18n";
import { serviceApi } from "@/shared/api/service";
import { Card } from "@/shared/ui/card";

type About = Awaited<ReturnType<typeof serviceApi.about>>;

/** The manager's version and licence, and the notices of the project and its third-party parts (`NOTICE`: DB-IP's
 * attribution among them). */
export function AboutSection() {
  const { t } = useI18n();
  const [about, setAbout] = React.useState<About | null>(null);
  React.useEffect(() => {
    let live = true;
    serviceApi.about().then(
      (read) => {
        if (live) setAbout(read);
      },
      () => undefined,
    );
    return () => {
      live = false;
    };
  }, []);
  if (!about) return null;
  return (
    <Card hue="brand" icon={Info} title={t("settings.about")}>
      <p className="text-[13px]">{t("settings.about_version", { version: about.version, license: about.license })}</p>
      <pre data-testid="about-notice" className="max-h-72 overflow-y-auto lx-well rounded-[12px] p-3.5 font-mono text-[11.5px] leading-relaxed whitespace-pre-wrap text-text-2 select-text">
        {about.notice}
      </pre>
    </Card>
  );
}
