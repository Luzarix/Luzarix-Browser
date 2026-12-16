/** Names of new profiles: the next free `Profile 7`, and numbered names for several at once. Pure functions. */

function numbered(base: string, taken: ReadonlySet<string>, from: number): number {
  let number = from;
  while (taken.has(`${base} ${number}`.toLowerCase())) number += 1;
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
 * from 1 (a name that already ends in a number continues from it).
 */
export function draftNames(name: string, count: number, existing: Iterable<string>): string[] {
  const taken = lowerSet(existing);
  const trimmed = name.trim();
  if (count <= 1 && !taken.has(trimmed.toLowerCase())) return [trimmed];
  const tail = /^(.*\S)\s+(\d+)$/.exec(trimmed);
  const base = tail ? tail[1] : trimmed;
  let number = tail ? Number(tail[2]) : 1;
  const names: string[] = [];
  for (let index = 0; index < Math.max(1, count); index += 1) {
    number = numbered(base, taken, number);
    names.push(`${base} ${number}`);
    taken.add(`${base} ${number}`.toLowerCase());
  }
  return names;
}
