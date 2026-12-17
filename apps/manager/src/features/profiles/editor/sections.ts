/** What a save sends: only the sections of the profile the editor changed (each replaces the stored one whole), so a
 * running profile can still get new start or network settings, and nothing unchanged is rewritten. */

import type { Profile, ProfileSections } from "@/shared/api/types";

const SECTIONS = ["device", "locale", "network", "noise", "behavior", "start", "automation"] as const;

/** JSON with object keys in order: two values are the same when their texts are. */
export function stableText(value: unknown): string {
  return JSON.stringify(value, (_key, field: unknown) =>
    field && typeof field === "object" && !Array.isArray(field)
      ? Object.fromEntries(Object.entries(field).sort(([a], [b]) => a.localeCompare(b)))
      : field,
  );
}

export function changedSections(original: Profile, draft: Profile): ProfileSections {
  const out: ProfileSections = {};
  for (const key of SECTIONS) {
    if (stableText(original[key]) !== stableText(draft[key])) Object.assign(out, { [key]: draft[key] });
  }
  const before = original.locks ?? [];
  const after = draft.locks ?? [];
  if (stableText(before) !== stableText(after)) out.locks = after;
  return out;
}

/** Sections that need the profile stopped (`profiles.update` refuses them while it runs). */
export function needsStop(sections: ProfileSections): boolean {
  return sections.device !== undefined || sections.noise !== undefined;
}
