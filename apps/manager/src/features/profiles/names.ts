/** Names of new profiles: the next free `Profile 7`, and numbered names for several at once. Pure functions. */

/** The longest name the service takes, characters. */
const LONGEST_NAME = 128;

/** `base` and what comes after it, the base cut where both together would be too long. */
function withEnding(base: string, ending: string): string {
  return [...base].slice(0, LONGEST_NAME - [...ending].length).join("").trimEnd() + ending;
}

function numbered(base: string, taken: ReadonlySet<string>, from: number): number {
  let number = from;
  while (taken.has(withEnding(base, ` ${number}`).toLowerCase())) number += 1;
  return number;
}

function lowerSet(names: Iterable<string>): Set<string> {
  return new Set([...names].map((name) => name.toLowerCase()));
}

/** The first free `<base> <n>`. */
export function nextName(base: string, existing: Iterable<string>): string {
  return `${base} ${numbered(base, lowerSet(existing), 1)}`;
}

/**
 * Names for `count` profiles: the name itself when it is one and free; otherwise `<name> <n>` with the free numbers
 * from 1 (a name that already ends in a number continues from it). A name that would be too long is cut.
 */
export function draftNames(name: string, count: number, existing: Iterable<string>): string[] {
  const taken = lowerSet(existing);
  const trimmed = withEnding(name.trim(), "");
  if (count <= 1 && !taken.has(trimmed.toLowerCase())) return [trimmed];
  const tail = /^(.*\S)\s+(\d+)$/.exec(trimmed);
  const base = tail ? tail[1] : trimmed;
  let number = tail ? Number(tail[2]) : 1;
  const names: string[] = [];
  for (let index = 0; index < Math.max(1, count); index += 1) {
    number = numbered(base, taken, number);
    names.push(withEnding(base, ` ${number}`));
    taken.add(names[index].toLowerCase());
  }
  return names;
}
