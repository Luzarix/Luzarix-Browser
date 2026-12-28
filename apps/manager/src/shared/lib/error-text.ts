import type { CommandError } from "@/shared/api/types";

type Translate = (key: string) => string;

/** The text of an error in the window's language: that of its detail when it is a code with a text of its own
 * (`errors.extension_signature`), or of its kind; the service's English text when there is neither. */
export function errorText(t: Translate, error: CommandError): string {
  for (const code of [error.detail, error.kind]) {
    const key = `errors.${code}`;
    const text = t(key);
    if (code && text !== key) return text;
  }
  return error.message;
}

/** What the service said about an error, for somebody who looks for its cause: its own words and its codes. */
export function errorDetail(t: Translate, error: CommandError): string {
  const codes = [error.kind, error.detail].filter(Boolean).join(", ");
  return error.message && error.message !== errorText(t, error) ? `${error.message} (${codes})` : codes;
}

/** An error as it is copied: the text on the screen and its detail. */
export function errorReport(t: Translate, error: CommandError): string {
  return `${errorText(t, error)}\n${errorDetail(t, error)}`;
}
