import type { CommandError } from "@/shared/api/types";

/** The text of an error in the window's language (`errors.<kind>`); the service's English text when there is none. */
export function errorText(t: (key: string) => string, error: CommandError): string {
  const key = `errors.${error.kind}`;
  const text = t(key);
  return text === key ? error.message : text;
}
