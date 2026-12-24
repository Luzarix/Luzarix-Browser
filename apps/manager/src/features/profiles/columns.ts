/** Columns of the profile table; the narrow ones drop out first as the window gets smaller. */

export interface Columns {
  /** CSS grid template of a row. */
  template: string;
  tags: boolean;
  folder: boolean;
  lastStart: boolean;
}

/** Height of a row, CSS pixels. */
export const ROW_HEIGHT = 44;

/** Between two columns, and after the last one, CSS pixels. */
export const COLUMN_GAP = 12;
export const ROW_END = 8;

/** The table's width each optional column needs to stand beside the others. */
const WIDE = 760;
const LAST_START_FROM = 820;
const FOLDER_FROM = 930;
const TAGS_FROM = 1040;

export function columnsFor(width: number): Columns {
  const tags = width >= TAGS_FROM;
  const folder = width >= FOLDER_FROM;
  const lastStart = width >= LAST_START_FROM;
  // Beside the folders in the smallest window (960 px) every column still fits, the row's buttons included.
  const parts = width >= WIDE ? ["44px", "110px", "minmax(150px,1.5fr)", "96px", "minmax(150px,1.4fr)"] : ["44px", "104px", "minmax(120px,2fr)", "88px", "minmax(150px,1.3fr)"];
  if (tags) parts.push("minmax(100px,1fr)");
  if (folder) parts.push("minmax(90px,0.9fr)");
  if (lastStart) parts.push("116px");
  parts.push("72px");
  return { template: parts.join(" "), tags, folder, lastStart };
}
