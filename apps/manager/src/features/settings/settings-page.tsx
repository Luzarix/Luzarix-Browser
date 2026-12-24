import { LoaderCircle, Settings } from "lucide-react";
import { useI18n } from "@/i18n/i18n";
import { errorText } from "@/shared/lib/error-text";
import { Button } from "@/shared/ui/button";
import { EmptyState } from "@/shared/ui/empty-state";
import { PageHeader } from "@/shared/ui/page-header";
import { useToast } from "@/shared/ui/toaster";
import { AboutSection } from "./about-section";
import { isComplete } from "./access";
import { AccessSection } from "./access-section";
import { ComputerSection } from "./computer-section";
import { NetworkSection } from "./network-sections";
import { ProgramSection } from "./program-section";
import { EngineSection, ProcessSection } from "./sections";
import { useSettings } from "./use-settings";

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
  const actions = (
    <>
      {state.error && <span className="mr-2 text-[13px] text-warning">{errorText(t, state.error)}</span>}
      <Button size="sm" variant="ghost" className="h-9" disabled={!state.dirty || state.saving} onClick={state.reset}>{t("settings.reset")}</Button>
      <Button data-testid="settings-save" size="sm" className="h-9" disabled={!state.dirty || state.saving || !isComplete(state.draft.remote_access)} onClick={() => void save()}>{t("settings.save")}</Button>
    </>
  );
  return (
    <div className="flex h-full flex-col">
      <PageHeader icon={Settings} title={t("settings.title")} actions={actions} />
      <div key={state.round} className="grid min-h-0 flex-1 auto-rows-min grid-cols-1 gap-4 overflow-y-auto px-5 pt-1 pb-6 min-[1100px]:grid-cols-2">
        <div className="flex min-w-0 flex-col gap-4">
          <EngineSection draft={state.draft} change={state.change} engines={engines} components={state.components} />
          <NetworkSection draft={state.draft} change={state.change} />
          <ProgramSection />
        </div>
        <div className="flex min-w-0 flex-col gap-4">
          <ProcessSection draft={state.draft} change={state.change} />
          <AccessSection draft={state.draft} change={state.change} round={state.round} />
          <ComputerSection />
          <AboutSection />
        </div>
      </div>
    </div>
  );
}
