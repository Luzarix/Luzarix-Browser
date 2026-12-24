/** Tags typed with commas: trimmed, without empty and repeated ones. */
export function tagsFrom(text: string): string[] {
  return [...new Set(text.split(",").map((tag) => tag.trim()).filter(Boolean))];
}
