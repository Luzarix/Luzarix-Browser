import { describe, expect, it } from "vitest";
import { profileSize, recipientCodes, sizeText, strongPassword, transferFileName } from "./transfer";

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
