import * as React from "react";
import { useI18n } from "@/i18n/i18n";
import type { Catalog } from "@/shared/api/types";
import type { Choice } from "@/shared/ui/choice-list";
import { Input } from "@/shared/ui/input";
import { Select } from "@/shared/ui/select";
import type { FieldDef } from "./fields";
import { coordinatesOf, coordinatesText, isCoordinates, startingPoint } from "./geo";
import { keyboardNames } from "./keyboards";

interface FieldInputProps {
  field: FieldDef;
  value: unknown;
  disabled: boolean;
  catalog: Catalog;
  /** What the service resolved for the field when it was auto (the geolocation's starting point). */
  resolved?: unknown;
  onChange: (value: unknown) => void;
}

const TIMEZONES: string[] = typeof Intl.supportedValuesOf === "function" ? Intl.supportedValuesOf("timeZone") : [];

/** A text box that takes its value on Enter or when it loses focus, and only a value matching `accept`. */
function CommittedText({ value, disabled, accept, onCommit }: {
  value: string;
  disabled: boolean;
  accept: (text: string) => unknown;
  onCommit: (value: unknown) => void;
}) {
  const [text, setText] = React.useState(value);
  const [shownFor, setShownFor] = React.useState(value);
  // A new value from outside (regenerated, reset) replaces what was typed.
  if (value !== shownFor) {
    setShownFor(value);
    setText(value);
  }
  const commit = () => {
    const parsed = accept(text.trim());
    if (parsed === undefined) setText(value);
    else if (text.trim() !== value) onCommit(parsed);
  };
  return (
    <Input
      value={text}
      disabled={disabled}
      className="h-8 text-[13px]"
      onChange={(event) => setText(event.target.value)}
      onBlur={commit}
      onKeyDown={(event) => event.key === "Enter" && commit()}
    />
  );
}

function numberIn(min: number, max: number) {
  return (text: string) => {
    const number = Number(text);
    return Number.isInteger(number) && number >= min && number <= max ? number : undefined;
  };
}

function languages(text: string): unknown {
  if (text === "auto") return "auto";
  const tags = text.split(/[\s,]+/).filter(Boolean);
  return tags.length >= 1 && tags.length <= 10 && tags.every((tag) => /^[a-z]{2,3}(-[A-Za-z0-9]{2,8})*$/.test(tag)) ? tags : undefined;
}

function CatalogSelect({ field, value, disabled, catalog, onChange }: FieldInputProps) {
  const current = value as { set: string; version: number };
  const sets = catalog.sets.filter((each) => field.kind === "catalog" && each.kind === field.catalog);
  const choices = sets.map((each) => ({ value: each.set.set, label: each.title }));
  if (!choices.some((choice) => choice.value === current.set)) choices.unshift({ value: current.set, label: current.set });
  return (
    <Select value={current.set} choices={choices} disabled={disabled} className="h-8 text-[13px]"
      onChange={(set) => onChange(sets.find((each) => each.set.set === set)?.set ?? current)} />
  );
}

/** Auto, or one of `choices`; a value that is not among them stays offered. */
function AutoSelect({ value, disabled, choices, onChange }: { value: string; disabled: boolean; choices: Choice[]; onChange: (value: string) => void }) {
  const { t } = useI18n();
  const missing = value !== "auto" && !choices.some((choice) => choice.value === value);
  const all = [{ value: "auto", label: t("value.auto") }, ...(missing ? [{ value, label: value }] : []), ...choices];
  return <Select value={value} choices={all} disabled={disabled} className="h-8 text-[13px]" onChange={onChange} />;
}

/** Auto, or one of the keyboards the catalogue has, by the names people know them. */
function KeyboardSelect({ value, disabled, catalog, onChange }: FieldInputProps) {
  const { language } = useI18n();
  const known = keyboardNames(catalog.keyboards, language).map(([tag, name]) => ({ value: tag, label: name }));
  return <AutoSelect value={String(value)} disabled={disabled} choices={known} onChange={onChange} />;
}

const ZONES = TIMEZONES.map((zone) => ({ value: zone, label: zone.replaceAll("_", " ") }));

/** Auto, or one of the time zones, found by typing a part of its name. */
function TimezoneSelect({ value, disabled, onChange }: FieldInputProps) {
  return <AutoSelect value={String(value)} disabled={disabled} choices={ZONES} onChange={onChange} />;
}

/** A choice whose first entry leaves the field out of the profile. */
function OptionalChoice({ field, value, disabled, onChange }: FieldInputProps) {
  const { t } = useI18n();
  if (field.kind !== "optional_choice") return null;
  const { member, absent, options } = field;
  const current = (value as Record<string, string> | undefined)?.[member] ?? absent;
  return (
    <Select value={current} disabled={disabled} className="h-8 text-[13px]" choices={[absent, ...options].map((option) => ({ value: option, label: t(`value.${option}`) }))}
      onChange={(next) => onChange(next === absent ? undefined : { [member]: next })} />
  );
}

/** Auto, blocked, or coordinates fixed by hand (`latitude, longitude[, accuracy m]`). */
function GeoInput({ value, disabled, resolved, onChange }: FieldInputProps) {
  const { t } = useI18n();
  const mode = isCoordinates(value) ? "fixed" : String(value);
  const pick = (next: string) => onChange(next === "fixed" ? startingPoint(resolved) : next);
  return (
    <div className="flex gap-2">
      <Select value={mode} disabled={disabled} className="h-8 w-[150px] shrink-0 text-[13px]" onChange={pick}
        choices={["auto", "block", "fixed"].map((option) => ({ value: option, label: t(`value.${option}`) }))} />
      {isCoordinates(value) && <CommittedText value={coordinatesText(value)} disabled={disabled} accept={coordinatesOf} onCommit={onChange} />}
    </div>
  );
}

/** The control of one field, by its kind. */
export function FieldInput(props: FieldInputProps) {
  const { t } = useI18n();
  const { field, value, disabled, onChange } = props;
  switch (field.kind) {
    case "catalog":
      return <CatalogSelect {...props} />;
    case "keyboard":
      return <KeyboardSelect {...props} />;
    case "timezone":
      return <TimezoneSelect {...props} />;
    case "geolocation":
      return <GeoInput {...props} />;
    case "optional_choice":
      return <OptionalChoice {...props} />;
    case "choice": {
      const options = field.options.includes(value as never) ? field.options : [value as string, ...field.options];
      const read = (text: string) => (typeof field.options[0] === "number" ? Number(text) : text);
      return (
        <Select value={String(value)} disabled={disabled} className="h-8 text-[13px]" onChange={(next) => onChange(read(next))}
          choices={options.map((option) => ({ value: String(option), label: typeof option === "number" ? String(option) : t(`value.${option}`) }))} />
      );
    }
    case "number":
      return <CommittedText value={String(value ?? "")} disabled={disabled} accept={numberIn(field.min, field.max)} onCommit={onChange} />;
    case "languages":
      return <CommittedText value={value === "auto" ? "auto" : (value as string[]).join(", ")} disabled={disabled} accept={languages} onCommit={onChange} />;
    default: {
      const pattern = field.pattern;
      const accept = (text: string) => ((field.kind === "auto_text" && text === "auto") || pattern.test(text) ? text : undefined);
      return <CommittedText value={String(value ?? "")} disabled={disabled} accept={accept} onCommit={onChange} />;
    }
  }
}
