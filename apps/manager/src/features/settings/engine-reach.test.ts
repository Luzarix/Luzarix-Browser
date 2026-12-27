import { describe, expect, it } from "vitest";
import { translate, type Language, type Vars } from "@/i18n/catalog";
import type { EngineInfo } from "@/shared/api/engine-types";
import { engineLines } from "./engine-reach";

const release = (version: string, rollout?: EngineInfo["rollout"], more?: Partial<EngineInfo>): EngineInfo =>
  ({ version, build: 1, channel: "release", rollout, ...more });

const lines = (language: Language, engines: EngineInfo[]) =>
  engineLines((key: string, vars?: Vars) => translate(language, key, vars), engines, language).map((line) => `${line.name}: ${line.text}`);

const all = { percent: 100 };
const fresh = { percent: 15, everybody_at: "2027-01-03T12:00:00Z" };

describe("the list of engines", () => {
  it("says how far a new engine has come and who has the others", () => {
    const engines = [release("161.0.1.1", fresh), release("160.0.1.1", { ...fresh, percent: 40 }), release("159.0.1.1", all)];
    expect(lines("en", engines)).toEqual([
      "161.0.1.1: Reaches 15% of the profiles now, all of them on January 3",
      "160.0.1.1: Reaches 40% of the profiles now, all of them on January 3",
      "159.0.1.1: For all other profiles",
    ]);
    expect(lines("ru", engines)[0]).toBe("161.0.1.1: Сейчас для 15 % профилей, для всех — 3 января");
  });

  it("says which engine everybody has and which one is only kept", () => {
    expect(lines("en", [release("161.0.1.1", all, { build: 2 }), release("160.0.1.1", all)])).toEqual([
      "161.0.1.1-lb2: For all profiles",
      "160.0.1.1: Kept in case you need to go back",
    ]);
  });

  it("passes over a withdrawn engine and a development build", () => {
    const engines = [
      { version: "162.0.1.1", channel: "dev" } as EngineInfo,
      release("161.0.1.1", undefined, { withdrawn: { reason: "Sites can tell it." } }),
      release("160.0.1.1", all),
    ];
    expect(lines("en", engines)).toEqual([
      "162.0.1.1: Development build",
      "161.0.1.1: Withdrawn: no profile moves to it any more",
      "160.0.1.1: For all profiles",
    ]);
  });
});
