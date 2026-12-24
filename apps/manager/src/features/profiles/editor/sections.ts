/** What a save sends: only the sections of the profile the editor changed (each replaces the stored one whole), so a
 * running profile can still get new start or network settings, and nothing unchanged is rewritten. */

import type { Profile, ProfileMeta, ProfileSections } from "@/shared/api/types";

const SECTIONS = ["device", "locale", "network", "noise", "behavior", "start", "automation"] as const;

/** JSON with object keys in order: two values are the same when their texts are. */
export function stableText(value: unknown): string {
  return JSON.stringify(value, (_key, field: unknown) =>
    field && typeof field === "object" && !Array.isArray(field)
      ? Object.fromEntries(Object.entries(field).sort(([a], [b]) => a.localeCompare(b)))
      : field,
  );
}

/** Name, folder, tags, labels, colour and notes as `profiles.update` takes them (`meta`, replaced whole); an empty
 * folder means the root. */
export function metaOf(profile: Profile): ProfileMeta {
  const folder = profile.folder?.trim();
  return {
    name: profile.name.trim(),
    ...(folder ? { folder } : {}),
    tags: profile.tags ?? [],
    labels: profile.labels ?? {},
    ...(profile.color ? { color: profile.color } : {}),
    notes: profile.notes ?? "",
  };
}

/** Tags from comma-separated text: trimmed, without empty and repeated ones. */
export function tagsFrom(text: string): string[] {
  return [...new Set(text.split(",").map((tag) => tag.trim()).filter((tag) => tag !== ""))];
}

export function changedSections(original: Profile, draft: Profile): ProfileSections {
  const out: ProfileSections = {};
  const meta = metaOf(draft);
  if (stableText(metaOf(original)) !== stableText(meta)) out.meta = meta;
  for (const key of SECTIONS) {
    if (stableText(original[key]) !== stableText(draft[key])) Object.assign(out, { [key]: draft[key] });
  }
  const before = original.locks ?? [];
  const after = draft.locks ?? [];
  if (stableText(before) !== stableText(after)) out.locks = after;
  return out;
}

/** The draft over a newer state of the stored profile: what was edited stays, the rest is as stored now. The extensions
 * that are on are never edited here: the service keeps their list. */
export function rebased(original: Profile, draft: Profile, stored: Profile): Profile {
  const edited = Object.keys({ ...original, ...draft }).filter((key) => stableText(original[key]) !== stableText(draft[key]));
  const next: Profile = { ...stored, ...Object.fromEntries(edited.map((key) => [key, draft[key]])) };
  return { ...next, start: { ...next.start, extensions: stored.start.extensions } };
}

/** Sections that need the profile stopped (`profiles.update` refuses them while it runs). */
export function needsStop(sections: ProfileSections): boolean {
  return sections.device !== undefined || sections.noise !== undefined;
}
