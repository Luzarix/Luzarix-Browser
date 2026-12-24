import { Check, ChevronsUpDown } from "lucide-react";
import { DropdownMenu as Menu } from "radix-ui";
import { LANGUAGE_NAMES, LANGUAGES, type Language } from "@/i18n/catalog";
import { useI18n } from "@/i18n/i18n";
import { cn } from "@/shared/lib/cn";

/** The language's two letters on a tile; the chosen one in the brand's colours. */
function Tile({ code, chosen }: { code: Language; chosen: boolean }) {
  return (
    <span
      className={cn(
        "grid size-8 shrink-0 place-items-center rounded-[10px] text-[12px] font-bold tracking-wide uppercase transition-[background,color,box-shadow] duration-200",
        chosen ? "lx-aurora-fill text-white shadow-[inset_0_1px_0_rgba(255,255,255,.35),0_6px_16px_-6px_rgba(91,140,255,.95)]" : "bg-white/[0.1] text-text-2",
      )}
    >
      {code}
    </span>
  );
}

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
          className="group flex w-full cursor-pointer flex-col items-center gap-1 rounded-[14px] border border-transparent py-2 outline-none transition-[background,border-color] duration-200 ease-lx hover:border-brand-300/30 hover:bg-white/[0.08] focus-visible:shadow-glow data-[state=open]:border-brand-300/45 data-[state=open]:bg-white/[0.1]"
        >
          <Tile code={language} chosen />
          <span className="flex items-center gap-0.5 text-[10.5px] font-medium text-text-2 group-hover:text-foreground">
            {LANGUAGE_NAMES[language]}
            <ChevronsUpDown className="size-2.5 opacity-70" />
          </span>
        </button>
      </Menu.Trigger>
      <Menu.Portal>
        <Menu.Content side="right" align="end" sideOffset={12} className="z-50 w-56 animate-pop rounded-[16px] border border-brand-200/20 bg-popover/95 p-1.5 shadow-e4 backdrop-blur-xl">
          <Menu.Label className="px-2.5 pt-1.5 pb-2 text-[11px] font-semibold tracking-wider text-text-3 uppercase">{t("nav.language")}</Menu.Label>
          <Menu.RadioGroup value={language} onValueChange={(next) => setLanguage(next as Language)}>
            {LANGUAGES.map((code) => (
              <Menu.RadioItem
                key={code}
                value={code}
                data-language={code}
                className="flex cursor-pointer items-center gap-3 rounded-[11px] px-2 py-1.5 outline-none select-none data-[highlighted]:bg-white/[0.1] data-[state=checked]:bg-brand-400/20"
              >
                <Tile code={code} chosen={code === language} />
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
