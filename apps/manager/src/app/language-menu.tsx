import { Check, ChevronsUpDown } from "lucide-react";
import { DropdownMenu as Menu } from "radix-ui";
import { LANGUAGE_FLAGS, LANGUAGE_NAMES, LANGUAGES, type Language } from "@/i18n/catalog";
import { useI18n } from "@/i18n/i18n";
import { Flag } from "@/shared/ui/flag";

/** The window's language at the foot of the sidebar: the one in use, and the list of all under it. */
export function LanguageMenu() {
  const { t, language, setLanguage } = useI18n();
  return (
    <Menu.Root modal={false}>
      <Menu.Trigger asChild>
        <button
          type="button"
          data-testid="language"
          aria-label={t("nav.language")}
          title={t("nav.language")}
          className="group flex w-full cursor-pointer flex-col items-center gap-1 rounded-[14px] border border-transparent py-2 outline-none transition-[background] duration-100 hover:bg-white/[0.06] focus-visible:shadow-glow data-[state=open]:border-brand-400/30 data-[state=open]:bg-white/[0.06]"
        >
          <Flag country={LANGUAGE_FLAGS[language]} className="h-6 text-[26px]" />
          <span className="flex items-center gap-0.5 text-[10.5px] font-medium text-text-2 group-hover:text-foreground">
            {LANGUAGE_NAMES[language]}
            <ChevronsUpDown className="size-2.5 opacity-70" />
          </span>
        </button>
      </Menu.Trigger>
      <Menu.Portal>
        <Menu.Content side="right" align="end" sideOffset={12} className="z-50 w-56 animate-pop rounded-[16px] border border-brand-200/14 bg-popover p-1.5 shadow-e4">
          <Menu.Label className="px-2.5 pt-1.5 pb-2 text-[11px] font-semibold tracking-wider text-text-3 uppercase">{t("nav.language")}</Menu.Label>
          <Menu.RadioGroup value={language} onValueChange={(next) => setLanguage(next as Language)}>
            {LANGUAGES.map((code) => (
              <Menu.RadioItem
                key={code}
                value={code}
                data-language={code}
                className="flex cursor-pointer items-center gap-3 rounded-[11px] px-2 py-1.5 outline-none select-none data-[highlighted]:bg-white/[0.07] data-[state=checked]:bg-brand-500/18"
              >
                <Flag country={LANGUAGE_FLAGS[code]} className="text-[24px]" />
                <span className="flex min-w-0 flex-1 flex-col">
                  <span className="text-[13px] font-medium">{LANGUAGE_NAMES[code]}</span>
                  {code !== language && <span className="text-[11px] text-text-3">{t(`language.${code}`)}</span>}
                </span>
                {code === language && <Check className="size-4 text-brand-300" />}
              </Menu.RadioItem>
            ))}
          </Menu.RadioGroup>
        </Menu.Content>
      </Menu.Portal>
    </Menu.Root>
  );
}
