/** Columns of the profile table; the narrow ones drop out first as the window gets smaller. */

export interface Columns {
  /** CSS grid template of a row. */
  template: string;
  /** The system by its name and not by its mark alone. */
  osName: boolean;
  tags: boolean;
  folder: boolean;
  lastStart: boolean;
}

/** Height of a row, CSS pixels. */
export const ROW_HEIGHT = 46;

/** Between two columns, and after the last one, CSS pixels. */
export const COLUMN_GAP = 12;
export const ROW_END = 8;

/** The table's width each optional column needs to stand beside the others. */
const WIDE = 760;
const LAST_START_FROM = 840;
const FOLDER_FROM = 942;
const TAGS_FROM = 1054;

export function columnsFor(width: number): Columns {
  const tags = width >= TAGS_FROM;
  const folder = width >= FOLDER_FROM;
  const lastStart = width >= LAST_START_FROM;
  // Beside the folders in the smallest window (960 px) every column still fits, the row's buttons included.
  const parts = width >= WIDE ? ["44px", "104px", "minmax(142px,1.4fr)", "86px", "minmax(150px,1.7fr)"] : ["44px", "102px", "minmax(134px,1.3fr)", "28px", "minmax(150px,1.2fr)"];
  if (tags) parts.push("minmax(100px,1fr)");
  if (folder) parts.push("minmax(90px,0.9fr)");
  if (lastStart) parts.push("108px");
  parts.push("104px");
  return { template: parts.join(" "), osName: width >= WIDE, tags, folder, lastStart };
}
