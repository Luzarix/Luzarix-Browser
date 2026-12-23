/** Imported profiles whose first start has not been reported yet: the service compares them with the sender's at that
 * start, and the window says how it went. Remembered across restarts of the window. */

const KEY = "luzarix-browser-manager.continuity";

export function awaited(): Set<string> {
  try {
    return new Set(JSON.parse(window.localStorage.getItem(KEY) ?? "[]") as string[]);
  } catch {
    return new Set();
  }
}

function keep(ids: Set<string>): void {
  try {
    window.localStorage.setItem(KEY, JSON.stringify([...ids]));
  } catch {
    // No storage: the report stays in the profile's editor.
  }
}

export function awaitContinuity(ids: string[]): void {
  keep(new Set([...awaited(), ...ids]));
}

export function forgetContinuity(id: string): void {
  const ids = awaited();
  ids.delete(id);
  keep(ids);
}
