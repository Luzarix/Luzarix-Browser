/** The keyboards of the catalogue (`de-AT`, `en-US-dvorak`) by the names people know them. */

/** Tags with their names in `language`, sorted by name; a variant keeps its own word (`English (United States), dvorak`). */
export function keyboardNames(tags: string[], language: string): [tag: string, name: string][] {
  const names = new Intl.DisplayNames([language], { type: "language", languageDisplay: "standard" });
  const nameOf = (tag: string) => {
    const [base, region, ...variant] = tag.split("-");
    return [names.of(`${base}-${region}`) ?? tag, ...variant].join(", ");
  };
  return tags.map((tag): [string, string] => [tag, nameOf(tag)]).sort((a, b) => a[1].localeCompare(b[1], language));
}
