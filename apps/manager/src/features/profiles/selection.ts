/** Selection of table rows: a click adds or removes a row, Shift+click adds a range, select all. Pure functions. */

export interface Selection {
  ids: ReadonlySet<string>;
  /** The row a Shift+click range starts from: the last one clicked. */
  anchor: string | null;
}

export const EMPTY_SELECTION: Selection = { ids: new Set(), anchor: null };

function between(order: readonly string[], from: string, to: string): string[] {
  const start = order.indexOf(from);
  const end = order.indexOf(to);
  if (start < 0 || end < 0) return [to];
  return order.slice(Math.min(start, end), Math.max(start, end) + 1);
}

/** The selection after a click on `id`; `order` is the table's visible order. Rows selected before stay selected;
 * with `range` every row from the last one clicked joins them. */
export function clickRow(selection: Selection, order: readonly string[], id: string, range: boolean): Selection {
  const ids = new Set(selection.ids);
  if (range && selection.anchor) {
    for (const each of between(order, selection.anchor, id)) ids.add(each);
  } else if (ids.has(id)) ids.delete(id);
  else ids.add(id);
  return { ids, anchor: id };
}

/** Every visible row, or none when all of them are selected already. */
export function toggleAll(selection: Selection, order: readonly string[]): Selection {
  const all = order.length > 0 && order.every((id) => selection.ids.has(id));
  return all ? EMPTY_SELECTION : { ids: new Set(order), anchor: order[0] ?? null };
}

/** Drops rows that are gone (deleted, or hidden by a filter). */
export function keepOnly(selection: Selection, visible: ReadonlySet<string>): Selection {
  if ([...selection.ids].every((id) => visible.has(id))) return selection;
  const ids = new Set([...selection.ids].filter((id) => visible.has(id)));
  const anchor = selection.anchor && visible.has(selection.anchor) ? selection.anchor : null;
  return { ids, anchor };
}
