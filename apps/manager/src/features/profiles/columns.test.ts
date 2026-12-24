import { describe, expect, it } from "vitest";
import { COLUMN_GAP, columnsFor, ROW_END } from "./columns";

/** The least width a row of this template takes. */
function least(template: string): number {
  const columns = template.split(" ").map((column) => Number(/(\d+)px/.exec(column)?.[1]));
  return columns.reduce((sum, width) => sum + width, 0) + (columns.length - 1) * COLUMN_GAP + ROW_END;
}

describe("columns of the profile table", () => {
  it("fit the table at every width of the window, the row's buttons included", () => {
    // 658 px: beside the folders in the smallest window.
    for (let width = 658; width <= 2400; width += 1) expect(least(columnsFor(width).template), `table of ${width} px`).toBeLessThanOrEqual(width);
  });

  it("show the folder in the window's first size", () => {
    expect(columnsFor(950)).toMatchObject({ folder: true, lastStart: true, tags: false });
  });
});
