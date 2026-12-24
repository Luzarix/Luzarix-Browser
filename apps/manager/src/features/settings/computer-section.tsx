import * as React from "react";
import { Monitor } from "lucide-react";
import { useI18n } from "@/i18n/i18n";
import { LANGUAGE_FLAGS, LANGUAGE_NAMES, LANGUAGES } from "@/i18n/catalog";
import { serviceApi } from "@/shared/api/service";
import { CopyText } from "@/shared/ui/copy-text";
import { Flag } from "@/shared/ui/flag";
import { Segmented } from "@/shared/ui/segmented";
import { Section } from "./sections";

interface Computer {
  dataDir: string | null;
  code: string | null;
}

/** The service's data folder and this computer's recipient code, read once. */
function useComputer(): Computer {
  const [computer, setComputer] = React.useState<Computer>({ dataDir: null, code: null });
  React.useEffect(() => {
    let live = true;
    const merge = (part: Partial<Computer>) => {
      if (live) setComputer((current) => ({ ...current, ...part }));
    };
    serviceApi.info().then((view) => merge({ dataDir: view.status.data_dir }), () => undefined);
    serviceApi.identity().then((identity) => merge({ code: identity.recipient_code }), () => undefined);
    return () => {
      live = false;
    };
  }, []);
  return computer;
}

function Line({ label, hint, children }: { label: string; hint?: string; children: React.ReactNode }) {
  return (
    <div className="flex flex-col gap-1.5">
      <span className="text-[12px] font-medium tracking-wide text-text-2">{label}</span>
      {children}
      {hint && <span className="text-[12px] text-text-3">{hint}</span>}
    </div>
  );
}

const LANGUAGE_OPTIONS = LANGUAGES.map((value) => ({ value, label: LANGUAGE_NAMES[value], icon: <Flag country={LANGUAGE_FLAGS[value]} className="text-[15px]" /> }));

/** This computer: the window's language (kept by the manager), the data folder and the recipient code. */
export function ComputerSection() {
  const { t, language, setLanguage } = useI18n();
  const { dataDir, code } = useComputer();
  return (
    <Section icon={Monitor} title={t("settings.computer")}>
      <Line label={t("settings.language")}>
        <Segmented value={language} onChange={setLanguage} options={LANGUAGE_OPTIONS} className="w-60" />
      </Line>
      <Line label={t("settings.data_dir")} hint={t("settings.data_dir_hint")}>
        {dataDir ? <CopyText text={dataDir} /> : <span className="text-[13px] text-text-3">…</span>}
      </Line>
      <Line label={t("settings.recipient_code")} hint={t("settings.recipient_code_hint")}>
        {code ? <CopyText text={code} testId="recipient-code" /> : <span className="text-[13px] text-text-3">…</span>}
      </Line>
    </Section>
  );
}
