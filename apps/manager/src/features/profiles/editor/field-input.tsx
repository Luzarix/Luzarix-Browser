import * as React from "react";
import { useI18n } from "@/i18n/i18n";
import type { Catalog } from "@/shared/api/types";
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
function CommittedText({ value, disabled, accept, list, onCommit }: {
  value: string;
  disabled: boolean;
  accept: (text: string) => unknown;
  list?: string;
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
      list={list}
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
  const known = sets.some((each) => each.set.set === current.set);
  return (
    <Select value={current.set} disabled={disabled} className="h-8 text-[13px]"
      onChange={(event) => onChange(sets.find((each) => each.set.set === event.target.value)?.set ?? current)}>
      {!known && <option value={current.set}>{current.set}</option>}
      {sets.map((each) => <option key={each.set.set} value={each.set.set}>{each.title}</option>)}
    </Select>
  );
}

/** Auto, or one of the keyboards the catalogue has, by the names people know them. */
function KeyboardSelect({ value, disabled, catalog, onChange }: FieldInputProps) {
  const { t, language } = useI18n();
  const known = keyboardNames(catalog.keyboards, language);
  const current = String(value);
  const missing = current !== "auto" && !known.some(([tag]) => tag === current);
  return (
    <Select value={current} disabled={disabled} className="h-8 text-[13px]" onChange={(event) => onChange(event.target.value)}>
      <option value="auto">{t("value.auto")}</option>
      {missing && <option value={current}>{current}</option>}
      {known.map(([tag, name]) => <option key={tag} value={tag}>{name}</option>)}
    </Select>
  );
}

/** A choice whose first entry leaves the field out of the profile. */
function OptionalChoice({ field, value, disabled, onChange }: FieldInputProps) {
  const { t } = useI18n();
  if (field.kind !== "optional_choice") return null;
  const { member, absent, options } = field;
  const current = (value as Record<string, string> | undefined)?.[member] ?? absent;
  return (
    <Select value={current} disabled={disabled} className="h-8 text-[13px]"
      onChange={(event) => onChange(event.target.value === absent ? undefined : { [member]: event.target.value })}>
      {[absent, ...options].map((option) => <option key={option} value={option}>{t(`value.${option}`)}</option>)}
    </Select>
  );
}

/** Auto, blocked, or coordinates fixed by hand (`latitude, longitude[, accuracy m]`). */
function GeoInput({ value, disabled, resolved, onChange }: FieldInputProps) {
  const { t } = useI18n();
  const mode = isCoordinates(value) ? "fixed" : String(value);
  const pick = (next: string) => onChange(next === "fixed" ? startingPoint(resolved) : next);
  return (
    <div className="flex gap-2">
      <Select value={mode} disabled={disabled} className="h-8 w-[150px] shrink-0 text-[13px]" onChange={(event) => pick(event.target.value)}>
        {["auto", "block", "fixed"].map((option) => <option key={option} value={option}>{t(`value.${option}`)}</option>)}
      </Select>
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
    case "geolocation":
      return <GeoInput {...props} />;
    case "optional_choice":
      return <OptionalChoice {...props} />;
    case "choice": {
      const options = field.options.includes(value as never) ? field.options : [value as string, ...field.options];
      const read = (text: string) => (typeof field.options[0] === "number" ? Number(text) : text);
      return (
        <Select value={String(value)} disabled={disabled} className="h-8 text-[13px]" onChange={(event) => onChange(read(event.target.value))}>
          {options.map((option) => <option key={String(option)} value={String(option)}>{typeof option === "number" ? String(option) : t(`value.${option}`)}</option>)}
        </Select>
      );
    }
    case "number":
      return <CommittedText value={String(value ?? "")} disabled={disabled} accept={numberIn(field.min, field.max)} onCommit={onChange} />;
    case "languages":
      return <CommittedText value={value === "auto" ? "auto" : (value as string[]).join(", ")} disabled={disabled} accept={languages} onCommit={onChange} />;
    default: {
      const pattern = field.pattern;
      const accept = (text: string) => ((field.kind === "auto_text" && text === "auto") || pattern.test(text) ? text : undefined);
      const list = field.kind === "auto_text" && field.list ? "lx-timezones" : undefined;
      return <CommittedText value={String(value ?? "")} disabled={disabled} accept={accept} list={list} onCommit={onChange} />;
    }
  }
}

/** The time zones the text boxes offer. */
export function TimezoneList() {
  return <datalist id="lx-timezones">{TIMEZONES.map((zone) => <option key={zone} value={zone} />)}</datalist>;
}
