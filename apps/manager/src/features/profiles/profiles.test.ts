import { describe, expect, it } from "vitest";
import type { ProfileRow, ProfileSummary } from "@/shared/api/types";
import { applyFilter, NO_FILTER } from "./filters";
import { draftNames, nextName } from "./names";
import { clickRow, EMPTY_SELECTION, keepOnly, toggleAll } from "./selection";
import { applyNotices, fromList, namesUnknownProxy, sortedRows } from "./store";

function profile(id: string, name: string, extra: Partial<ProfileSummary> = {}): ProfileSummary {
  return { id, name, os: "windows", status: "stopped", revision: 1, ...extra };
}

const LIST = [
  profile("a", "Shop 10", { folder: "Shops", tags: ["eu"] }),
  profile("b", "Shop 2", { folder: "Shops", status: "running" }),
  profile("c", "Mail", { os: "macos" }),
];

describe("store", () => {
  it("orders names with numbers naturally", () => {
    expect(sortedRows(fromList(LIST)).map((row) => row.name)).toEqual(["Mail", "Shop 2", "Shop 10"]);
  });

  it("applies a batch of events in order", () => {
    const { profiles, proxiesChanged } = applyNotices(fromList(LIST), [
      { method: "profile.added", params: { profile: profile("d", "Ads") } },
      { method: "profile.state", params: { id: "a", status: "crashed", error: "engine exited" } },
      { method: "profile.removed", params: { id: "c" } },
      { method: "proxy.health", params: {} },
    ]);
    expect([...profiles.keys()].sort()).toEqual(["a", "b", "d"]);
    expect(profiles.get("a")).toMatchObject({ status: "crashed", error: "engine exited" });
    expect(proxiesChanged).toBe(true);
  });

  it("keeps the same map when no profile event came", () => {
    const profiles = fromList(LIST);
    expect(applyNotices(profiles, [{ method: "engine.install_progress", params: {} }]).profiles).toBe(profiles);
  });

  it("notices a proxy that came with an imported profile", () => {
    const notices = [{ method: "profile.added", params: { profile: profile("d", "Ads", { proxy: "p2" }) } }];
    expect(namesUnknownProxy(notices, new Map([["p1", {}]]))).toBe(true);
    expect(namesUnknownProxy(notices, new Map([["p2", {}]]))).toBe(false);
    expect(namesUnknownProxy([{ method: "profile.state", params: { id: "a" } }], new Map())).toBe(false);
  });

  it("knows what a starting profile waits for, until it goes on", () => {
    const waiting = applyNotices(fromList(LIST), [{ method: "profile.state", params: { id: "a", status: "starting", waiting_for: "engine" } }]);
    expect(waiting.profiles.get("a")).toMatchObject({ status: "starting", waiting_for: "engine" });
    const goesOn = applyNotices(waiting.profiles, [{ method: "profile.state", params: { id: "a", status: "starting", engine: "158.0.1.2" } }]);
    expect(goesOn.profiles.get("a")?.waiting_for).toBeUndefined();
  });

  it("clears the last error when a profile starts again", () => {
    const crashed = applyNotices(fromList(LIST), [{ method: "profile.state", params: { id: "a", status: "crashed", error: "x" } }]);
    const starting = applyNotices(crashed.profiles, [{ method: "profile.state", params: { id: "a", status: "starting" } }]);
    expect(starting.profiles.get("a")?.error).toBeUndefined();
  });
});

describe("filters", () => {
  const rows: ProfileRow[] = sortedRows(fromList(LIST));

  it("narrows by folder, status, OS and words", () => {
    expect(applyFilter(rows, { ...NO_FILTER, folder: { kind: "folder", name: "Shops" } })).toHaveLength(2);
    expect(applyFilter(rows, { ...NO_FILTER, folder: { kind: "folder", name: "SHOPS" } })).toHaveLength(2);
    expect(applyFilter(rows, { ...NO_FILTER, folder: { kind: "root" } }).map((r) => r.id)).toEqual(["c"]);
    expect(applyFilter(rows, { ...NO_FILTER, status: "running" }).map((r) => r.id)).toEqual(["b"]);
    expect(applyFilter(rows, { ...NO_FILTER, os: "macos" }).map((r) => r.id)).toEqual(["c"]);
    expect(applyFilter(rows, { ...NO_FILTER, search: "shop EU" }).map((r) => r.id)).toEqual(["a"]);
  });
});

describe("selection", () => {
  const order = ["a", "b", "c", "d"];

  it("adds a row with each click, takes it back with the next one", () => {
    let selection = clickRow(EMPTY_SELECTION, order, "b", false);
    selection = clickRow(selection, order, "d", false);
    expect([...selection.ids]).toEqual(["b", "d"]);
    selection = clickRow(selection, order, "b", false);
    expect([...selection.ids]).toEqual(["d"]);
  });

  it("adds a range from the last row clicked with Shift", () => {
    let selection = clickRow(EMPTY_SELECTION, order, "a", false);
    selection = clickRow(selection, order, "c", false);
    selection = clickRow(selection, order, "d", true);
    expect([...selection.ids].sort()).toEqual(["a", "c", "d"]);
    expect([...clickRow(EMPTY_SELECTION, order, "b", true).ids]).toEqual(["b"]);
  });

  it("selects all, then none", () => {
    const all = toggleAll(EMPTY_SELECTION, order);
    expect(all.ids.size).toBe(4);
    expect(toggleAll(all, order).ids.size).toBe(0);
  });

  it("forgets rows that are gone", () => {
    const selection = toggleAll(EMPTY_SELECTION, order);
    expect([...keepOnly(selection, new Set(["a", "c"])).ids]).toEqual(["a", "c"]);
  });
});

describe("names", () => {
  it("finds the next free number", () => {
    expect(nextName("Profile", ["Profile 1", "profile 2"])).toBe("Profile 3");
  });

  it("numbers several profiles and keeps a free single name", () => {
    expect(draftNames("Shop", 1, [])).toEqual(["Shop"]);
    expect(draftNames("Shop", 3, ["Shop 2"])).toEqual(["Shop 1", "Shop 3", "Shop 4"]);
    expect(draftNames("Shop 7", 2, [])).toEqual(["Shop 7", "Shop 8"]);
    expect(draftNames("Mail", 1, ["Mail"])).toEqual(["Mail 1"]);
  });

  it("cuts a name that would be too long", () => {
    const long = "я".repeat(128);
    expect(draftNames(`${long} (copy)`, 1, [])).toEqual([long]);
    expect(draftNames(`${long} (copy)`, 1, [long])).toEqual([`${"я".repeat(126)} 1`]);
  });
});
