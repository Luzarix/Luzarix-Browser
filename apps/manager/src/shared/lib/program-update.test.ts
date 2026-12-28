import { describe, expect, it } from "vitest";
import { translate, type Vars } from "@/i18n/catalog";
import { percent, stageText } from "./program-update";

const t = (key: string, vars?: Vars) => translate("en", key, vars);

describe("an update of the program", () => {
  it("shows how much is downloaded once the size is known", () => {
    expect(percent({ stage: "downloading", version: "0.2.0", done: 5, total: null })).toBeNull();
    expect(percent({ stage: "downloading", version: "0.2.0", done: 1, total: 3 })).toBe(33);
    expect(percent({ stage: "downloading", version: "0.2.0", done: 4, total: 3 })).toBe(100);
  });

  it("names the version it is about", () => {
    expect(stageText(t, { stage: "latest" }, "0.1.0")).toContain("0.1.0");
    expect(stageText(t, { stage: "ready", version: "0.2.0" }, "0.1.0")).toContain("0.2.0");
    expect(stageText(t, { stage: "failed", message: "timeout" }, "0.1.0")).not.toContain("timeout");
  });
});
