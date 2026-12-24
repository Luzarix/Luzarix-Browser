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

export function columnsFor(width: number): Columns {
  const tags = width >= 1040;
  const folder = width >= 900;
  const lastStart = width >= 780;
  // Beside the folders in the smallest window (960 px) every column still fits, the row's buttons included.
  const parts = width >= 760 ? ["44px", "120px", "minmax(160px,2fr)", "104px", "minmax(150px,1.3fr)"] : ["44px", "104px", "minmax(120px,2fr)", "88px", "minmax(150px,1.3fr)"];
  if (tags) parts.push("minmax(100px,1fr)");
  if (folder) parts.push("minmax(100px,0.9fr)");
  if (lastStart) parts.push("128px");
  parts.push(width >= 760 ? "84px" : "72px");
  return { template: parts.join(" "), tags, folder, lastStart };
}
