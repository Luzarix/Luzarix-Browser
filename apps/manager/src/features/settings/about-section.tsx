import * as React from "react";
import { Info } from "lucide-react";
import { useI18n } from "@/i18n/i18n";
import { serviceApi } from "@/shared/api/service";
import { Section } from "./sections";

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
    <Section icon={Info} title={t("settings.about")}>
      <p className="text-[13px]">{t("settings.about_version", { version: about.version, license: about.license })}</p>
      <pre data-testid="about-notice" className="max-h-72 overflow-y-auto rounded-[10px] border border-white/[0.06] bg-surface-2/60 p-3 font-mono text-[11.5px] leading-relaxed whitespace-pre-wrap text-text-2 select-text">
        {about.notice}
      </pre>
    </Section>
  );
}
