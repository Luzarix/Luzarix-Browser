/** What a list of choices does with a search and with keys. Pure functions. */

/** The part of a choice a search and the keys look at. */
export interface Named {
  label: string;
  /** More words the search finds it by, shown small beside the label. */
  note?: string;
}

/** The choices with every word of `query` in them, in the order given. */
export function matching<C extends Named>(choices: C[], query: string): C[] {
  const words = query.toLowerCase().split(/\s+/).filter(Boolean);
  if (words.length === 0) return choices;
  return choices.filter((choice) => {
    const text = `${choice.label} ${choice.note ?? ""}`.toLowerCase();
    return words.every((word) => text.includes(word));
  });
}

const PAGE = 8;

/** Where a key moves the highlight in a list of `count`; `null` for the keys that do not move it. */
export function moved(active: number, count: number, key: string): number | null {
  if (count === 0) return null;
  const last = count - 1;
  switch (key) {
    case "ArrowDown": return active >= last ? 0 : active + 1;
    case "ArrowUp": return active <= 0 ? last : active - 1;
    case "PageDown": return Math.min(last, active + PAGE);
    case "PageUp": return Math.max(0, active - PAGE);
    case "Home": return 0;
    case "End": return last;
    default: return null;
  }
}

/** The next choice after `active` that starts with `letter`, going round; `active` when there is none. */
export function startingWith(choices: Named[], active: number, letter: string): number {
  const wanted = letter.toLowerCase();
  for (let step = 1; step <= choices.length; step += 1) {
    const index = (active + step) % choices.length;
    if (choices[index].label.toLowerCase().startsWith(wanted)) return index;
  }
  return active;
}
