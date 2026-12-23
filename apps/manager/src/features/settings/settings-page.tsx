import { LoaderCircle } from "lucide-react";
import { useI18n } from "@/i18n/i18n";
import { errorText } from "@/shared/lib/error-text";
import { Button } from "@/shared/ui/button";
import { EmptyState } from "@/shared/ui/empty-state";
import { useToast } from "@/shared/ui/toaster";
import { AboutSection } from "./about-section";
import { ComputerSection } from "./computer-section";
import { AccessSection, NetworkSection } from "./network-sections";
import { EngineSection, ProcessSection, Section } from "./sections";
import { useSettings } from "./use-settings";

/** Program updates come with the installer (WU-B6-08); until a release exists there is nothing to update. */
function ProgramSection() {
  const { t } = useI18n();
  return (
    <Section title={t("settings.program")}>
      <p className="text-[13px] text-text-2">{t("settings.program_none")}</p>
    </Section>
  );
}

/** The service's settings (engine updates and default, processes, network, API access; Save replaces them all) and
 * this computer's language, data folder and recipient code. */
export function SettingsPage() {
  const { t } = useI18n();
  const toast = useToast();
  const state = useSettings();
  const engines = state.engines;
  if (!state.draft) {
    if (state.error) return <EmptyState icon={LoaderCircle} title={t("settings.title")} text={errorText(t, state.error)} />;
    return <EmptyState icon={LoaderCircle} title={t("settings.loading")} className="[&_svg]:animate-spin-slow" />;
  }
  const save = async () => {
    if (await state.save()) toast(t("settings.saved"));
  };
  return (
    <div className="flex h-full flex-col">
      <div className="flex items-center gap-2 px-6 py-4">
        <h1 className="text-[17px] font-semibold tracking-tight">{t("settings.title")}</h1>
        {state.error && <span className="ml-4 text-[13px] text-warning">{errorText(t, state.error)}</span>}
        <div className="ml-auto flex gap-2">
          <Button size="sm" variant="ghost" disabled={!state.dirty || state.saving} onClick={state.reset}>{t("settings.reset")}</Button>
          <Button data-testid="settings-save" size="sm" disabled={!state.dirty || state.saving} onClick={() => void save()}>{t("settings.save")}</Button>
        </div>
      </div>
      <div key={state.round} className="grid min-h-0 flex-1 auto-rows-min grid-cols-1 gap-4 overflow-y-auto px-6 pb-6 xl:grid-cols-2">
        <EngineSection draft={state.draft} change={state.change} engines={engines} components={state.components} />
        <ProcessSection draft={state.draft} change={state.change} />
        <NetworkSection draft={state.draft} change={state.change} />
        <AccessSection draft={state.draft} change={state.change} />
        <ComputerSection />
        <ProgramSection />
        <AboutSection />
      </div>
    </div>
  );
}
