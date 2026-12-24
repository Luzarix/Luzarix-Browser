import { expect, test } from "vitest";
import { matching, moved, startingWith } from "./choices";

const CHOICES = [{ label: "Germany", note: "DE" }, { label: "Greece" }, { label: "United States", note: "US" }];

test("a search finds every word, in the label or the note", () => {
  expect(matching(CHOICES, "").length).toBe(3);
  expect(matching(CHOICES, " gr ").map((each) => each.label)).toEqual(["Greece"]);
  expect(matching(CHOICES, "states us").map((each) => each.label)).toEqual(["United States"]);
  expect(matching(CHOICES, "mars")).toEqual([]);
});

test("keys move the highlight and go round at the ends", () => {
  expect([moved(2, 3, "ArrowDown"), moved(0, 3, "ArrowUp"), moved(1, 3, "Home"), moved(1, 3, "End")]).toEqual([0, 2, 0, 2]);
  expect([moved(0, 20, "PageDown"), moved(19, 20, "PageDown"), moved(3, 20, "PageUp")]).toEqual([8, 19, 0]);
  expect([moved(0, 0, "ArrowDown"), moved(0, 3, "a")]).toEqual([null, null]);
});

test("a letter goes to the next choice that starts with it", () => {
  expect([startingWith(CHOICES, 0, "g"), startingWith(CHOICES, 1, "G"), startingWith(CHOICES, 0, "x")]).toEqual([1, 0, 0]);
});
