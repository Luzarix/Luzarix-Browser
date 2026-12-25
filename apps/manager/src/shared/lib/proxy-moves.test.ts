import { expect, test } from "vitest";
import { movesByItself } from "./proxy-moves";

test("a proxy that keeps its address for hours is not marked", () => {
  const after = (exit_lasts_s?: number) => movesByItself({ ok: true, checked_at: "2026-12-25T10:00:00Z", exit_lasts_s });
  expect([after(), after(20), after(308), after(6 * 3600)]).toEqual([null, 1, 5, null]);
});
