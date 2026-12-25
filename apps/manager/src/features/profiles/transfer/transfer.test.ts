import { describe, expect, it } from "vitest";
import { percentOf, profileSize, recipientCodes, sizeText, strongPassword, transferFileName, chosenSize, totalsOf } from "./transfer";

const CODE = "lbr1qpzry9x8gf2tvdw0s3jn54khce6mua7l";

describe("transfer rules", () => {
  it("reads recipient codes and names what is not one", () => {
    expect(recipientCodes(`${CODE}\n${CODE}, lbr1bad oops`)).toEqual({ codes: [CODE], invalid: ["lbr1bad", "oops"] });
  });

  it("makes a long password of unmistakable characters", () => {
    const password = strongPassword((bytes) => bytes.map((_, index) => index * 7));
    expect(password).toMatch(/^([a-z2-9]{4}-){5}[a-z2-9]{4}$/);
    expect(password).not.toMatch(/[ilo01]/);
    expect(strongPassword()).not.toBe(strongPassword());
  });

  it("names files after the profile or the count, sizes in plain units", () => {
    const now = new Date("2026-12-18T12:00:00Z");
    expect(transferFileName(["Shop"], "2 profiles", now)).toBe("Shop 2026-12-18");
    expect(transferFileName(["A", "B"], "2 profiles", now)).toBe("2 profiles 2026-12-18");
    expect([sizeText(512), sizeText(1536), sizeText(25 * 1024 * 1024)]).toEqual(["512 B", "1.5 KB", "25 MB"]);
    expect(profileSize({ id: "p", name: "n", revision: 1, os: "windows", parts: { data: 10, state: 5 } })).toBe(15);
  });
});

describe("progress", () => {
  const told = (method: string, path: string, done: number, total?: number) => ({ method, params: { path, done_bytes: done, total_bytes: total } });
  it("takes the newest report of its own file", () => {
    const notices = [
      told("profile.export_progress", "C:/Downloads/Shop.lbprofile", 10, 200),
      told("profile.export_progress", "C:/Downloads/Shop.lbprofile", 91, 200),
      told("profile.export_progress", "C:/Downloads/Other.lbprofile", 200, 200),
      told("profile.import_progress", "C:/Downloads/Shop.lbprofile", 200, 200),
    ];
    expect(percentOf(notices, "profile.export_progress", "Shop.lbprofile")).toBe(45);
    expect(percentOf(notices, "profile.export_progress", "None.lbprofile")).toBeNull();
    expect(percentOf([told("profile.export_progress", "a", 5)], "profile.export_progress", "a")).toBeNull();
  });
});

describe("export sizes", () => {
  const totals = totalsOf({
    profiles: [
      { id: "a", name: "A", parts: { passport: 10, site_data: 100, history: 50, caches: 1000 }, sites: { "a.example": 40 } },
      { id: "b", name: "B", parts: { passport: 10, site_data: 30 }, sites: { "a.example": 5, "b.example": 20 } },
    ],
  });
  const include = { history: true, passwords: true, proxy: true, extensions: true, caches: false };

  it("adds profiles up, the largest site first", () => {
    expect(totals.parts.site_data).toBe(130);
    expect(totals.sites).toEqual([["a.example", 45], ["b.example", 20]]);
  });

  it("counts the chosen parts without the sites left out", () => {
    expect(chosenSize(totals, include, new Set())).toBe(200);
    expect(chosenSize(totals, { ...include, history: false }, new Set(["a.example"]))).toBe(105);
  });
});
