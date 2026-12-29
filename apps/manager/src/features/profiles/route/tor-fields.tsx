import * as React from "react";
import { Info } from "lucide-react";
import { useI18n } from "@/i18n/i18n";
import { torApi, type TorCountry } from "@/shared/api/tor";
import type { TorRoute } from "@/shared/api/types";
import type { Choice } from "@/shared/ui/choice-list";
import { Flag } from "@/shared/ui/flag";
import { Select } from "@/shared/ui/select";

function useCountries(): TorCountry[] {
  const [countries, setCountries] = React.useState<TorCountry[]>([]);
  React.useEffect(() => {
    let live = true;
    // Without the list the profile leaves anywhere, or stays with its country.
    torApi.countries().then(
      (list) => {
        if (live) setCountries(list.countries);
      },
      () => undefined,
    );
    return () => {
      live = false;
    };
  }, []);
  return countries;
}

/** What Tor means for the user, said before it is chosen for an account that matters. */
export function TorNotice() {
  const { t } = useI18n();
  return (
    <p data-testid="tor-notice" className="flex gap-2 text-[12px] leading-[17px] text-text-2">
      <Info className="mt-px size-4 shrink-0 text-brand-300" />
      <span>{t("tor.notice")}</span>
    </p>
  );
}

/** The country a profile leaves the Tor network in, and what to know about Tor. */
export function TorFields({ value, onChange }: { value: TorRoute; onChange: (route: TorRoute) => void }) {
  const { t, tp, language } = useI18n();
  const countries = useCountries();
  const names = new Intl.DisplayNames([language], { type: "region" });
  const listed: Choice[] = countries.map(({ country, exits }) => ({
    value: country,
    label: names.of(country) ?? country,
    note: tp("tor.exits", exits),
    icon: <Flag country={country} />,
  }));
  const chosen = value.country;
  if (chosen && !countries.some(({ country }) => country === chosen)) {
    listed.unshift({ value: chosen, label: names.of(chosen) ?? chosen, icon: <Flag country={chosen} /> });
  }
  const choices: Choice[] = [{ value: "", label: t("tor.anywhere") }, ...listed];
  return (
    <div className="flex flex-col gap-2">
      <Select testId="tor-country" aria-label={t("tor.country")} value={chosen ?? ""} choices={choices}
        onChange={(country) => onChange(country ? { country } : {})} />
      <TorNotice />
    </div>
  );
}
