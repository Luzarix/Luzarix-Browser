import type { CommandError } from "@/shared/api/types";

/** The text of an error in the window's language: that of its detail when it is a code with a text of its own
 * (`errors.extension_signature`), or of its kind; the service's English text when there is neither. */
export function errorText(t: (key: string) => string, error: CommandError): string {
  for (const code of [error.detail, error.kind]) {
    const key = `errors.${code}`;
    const text = t(key);
    if (code && text !== key) return text;
  }
  return error.message;
}
