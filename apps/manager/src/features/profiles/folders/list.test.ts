import { describe, expect, it } from "vitest";
import type { ProfileRow } from "@/shared/api/types";
import { dragged, folderList, idsIn, nameProblem } from "./list";

const row = (id: string, folder?: string): ProfileRow => ({ id, name: id, folder, os: "windows", status: "stopped", revision: 1 });
const ROWS = [row("a", "Shops"), row("b", "Shops"), row("c"), row("d", "Mail 10")];

describe("the folders of the panel", () => {
  it("are those the service keeps, the empty ones too, with the profiles in them now", () => {
    const kept = [{ name: "Shops", color: "teal" as const, profiles: 0 }, { name: "Mail 10", profiles: 0 }, { name: "Mail 2", profiles: 9 }];
    expect(folderList(kept, ROWS)).toEqual({
      folders: [{ name: "Mail 2", count: 0 }, { name: "Mail 10", count: 1 }, { name: "Shops", color: "teal", count: 2 }],
      root: 1,
      total: 4,
    });
  });

  it("are those the profiles name while the service was not asked", () => {
    expect(folderList(null, ROWS).folders).toEqual([{ name: "Mail 10", count: 1 }, { name: "Shops", count: 2 }]);
  });

  it("do not come back for a moment under the old name of a renamed one", () => {
    expect(folderList([{ name: "Stores", profiles: 2 }, { name: "Mail 10", profiles: 1 }], ROWS).folders.map((folder) => folder.name)).toEqual(["Mail 10", "Stores"]);
  });
});

describe("the name of a folder", () => {
  const folders = [{ name: "Shops", count: 2 }, { name: "Mail", count: 0 }];

  it("is taken in any spelling", () => {
    expect(nameProblem(" shops ", folders)).toBe("taken");
    expect(nameProblem("Shop", folders)).toBeNull();
  });

  it("may change its own spelling", () => {
    expect(nameProblem("SHOPS", folders, "Shops")).toBeNull();
    expect(nameProblem("mail", folders, "Shops")).toBe("taken");
  });
});

describe("profiles and folders", () => {
  it("knows the profiles of a folder", () => {
    expect(idsIn(ROWS, "shops")).toEqual(["a", "b"]);
  });

  it("drags the selected ones together, and another row alone", () => {
    expect(dragged("a", new Set(["a", "c"]))).toEqual(["a", "c"]);
    expect(dragged("b", new Set(["a", "c"]))).toEqual(["b"]);
  });
});
