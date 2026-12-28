import { Check, ChevronsUpDown } from "lucide-react";
import { DropdownMenu as Menu } from "radix-ui";
import { LANGUAGE_FLAGS, LANGUAGE_NAMES, LANGUAGES, type Language } from "@/i18n/catalog";
import { useI18n } from "@/i18n/i18n";
import { cn } from "@/shared/lib/cn";
import { Flag } from "@/shared/ui/flag";
import { MENU_ITEM } from "@/shared/ui/menu";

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
          className="group flex w-full cursor-pointer flex-col items-center gap-1 rounded-[15px] py-2 outline-none transition-colors duration-100 hover:bg-white/[0.055] focus-visible:shadow-glow data-[state=open]:bg-white/[0.07]"
        >
          <Flag country={LANGUAGE_FLAGS[language]} className="h-6 text-[26px]" />
          <span className="flex items-center gap-0.5 text-[11px] font-medium text-text-2 group-hover:text-foreground">
            {LANGUAGE_NAMES[language]}
            <ChevronsUpDown className="size-2.5 opacity-70" />
          </span>
        </button>
      </Menu.Trigger>
      <Menu.Portal>
        <Menu.Content side="right" align="end" sideOffset={12} className="lx-popover z-[65] w-56 animate-pop p-1.5">
          <Menu.Label className="px-2.5 pt-1.5 pb-2 text-[11px] font-semibold tracking-[0.1em] text-brand-300 uppercase">{t("nav.language")}</Menu.Label>
          <Menu.RadioGroup value={language} onValueChange={(next) => setLanguage(next as Language)}>
            {LANGUAGES.map((code) => (
              <Menu.RadioItem
                key={code}
                value={code}
                data-language={code}
                className={cn(MENU_ITEM, "h-12 gap-3")}
              >
                <Flag country={LANGUAGE_FLAGS[code]} className="text-[24px]" />
                <span className="flex min-w-0 flex-1 flex-col">
                  <span className="font-medium text-foreground">{LANGUAGE_NAMES[code]}</span>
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
