/** Selection of table rows: click, Ctrl+click, Shift+click ranges, select all. Pure functions. */

export interface Selection {
  ids: ReadonlySet<string>;
  /** The row a Shift+click range starts from. */
  anchor: string | null;
}

export const EMPTY_SELECTION: Selection = { ids: new Set(), anchor: null };

export interface Modifiers {
  /** Shift: a range from the anchor. */
  range: boolean;
  /** Ctrl (or a checkbox): add or remove one row. */
  toggle: boolean;
}

function between(order: readonly string[], from: string, to: string): string[] {
  const start = order.indexOf(from);
  const end = order.indexOf(to);
  if (start < 0 || end < 0) return [to];
  return order.slice(Math.min(start, end), Math.max(start, end) + 1);
}

/** The selection after a click on `id`; `order` is the table's visible order. */
export function clickRow(selection: Selection, order: readonly string[], id: string, modifiers: Modifiers): Selection {
  if (modifiers.range && selection.anchor) {
    const range = between(order, selection.anchor, id);
    const ids = new Set(modifiers.toggle ? selection.ids : []);
    for (const each of range) ids.add(each);
    return { ids, anchor: selection.anchor };
  }
  if (modifiers.toggle) {
    const ids = new Set(selection.ids);
    if (ids.has(id)) ids.delete(id);
    else ids.add(id);
    return { ids, anchor: id };
  }
  return { ids: new Set([id]), anchor: id };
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
