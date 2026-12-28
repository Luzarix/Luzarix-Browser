import { describe, expect, it } from "vitest";
import type { EngineInstallState } from "@/shared/api/engine-types";
import { NO_ENGINE_VIEW } from "@/shared/lib/engine-view";
import { megabytes, minutesLeft, standing } from "./standing";

const MB = 1024 * 1024;
const view = (state: Partial<EngineInstallState>) => ({ ...NO_ENGINE_VIEW, state: { stage: "idle" as const, done_bytes: 0, missing: false, ...state } });
const failure = (detail?: string) => ({ stage: "failed" as const, error: { message: "no way", data: { kind: "engine_unavailable", detail } } });
const LOADING = { stage: "downloading" as const, version: "0.2.0", done: MB, total: 4 * MB };

describe("the indicator", () => {
  it("shows the engine on its way before an update of the program", () => {
    const engine = view({ stage: "downloading", version: "158.0.1.2", missing: true, done_bytes: 43 * MB, total_bytes: 100 * MB });
    expect(standing(engine, LOADING, false, [])).toMatchObject({ kind: "engine", percent: 43, version: "158.0.1.2" });
    expect(standing(view({}), LOADING, false, ["158.0.1.2"])).toMatchObject({ kind: "program", percent: 25 });
  });

  it("says that the engine is missing or did not come, and why", () => {
    expect(standing(view({ missing: true }), undefined, false, [])).toMatchObject({ kind: "missing", hue: "warning" });
    expect(standing(view({ missing: true, ...failure("cancelled") }), undefined, false, [])).toMatchObject({ kind: "missing" });
    expect(standing(view({ missing: true, ...failure("engine_download") }), undefined, false, [])).toMatchObject({ kind: "failed", error: { detail: "engine_download" } });
  });

  it("rests on the installed engine, and says nothing of what it does not know", () => {
    expect(standing(view({}), { stage: "latest" }, false, ["158.0.1.2", "157.0.1.1"])).toEqual({ kind: "rest", version: "158.0.1.2" });
    expect(standing(view({ stage: "checking" }), undefined, false, ["158.0.1.2"])?.kind).toBe("rest");
    expect(standing(view(failure()), undefined, false, ["158.0.1.2"])?.kind).toBe("rest");
    expect(standing(NO_ENGINE_VIEW, undefined, false, [])).toBeNull();
  });

  it("is glad for a moment about an engine that arrived", () => {
    expect(standing(view({ stage: "installed", version: "158.0.1.2" }), { stage: "ready", version: "0.2.0" }, true, ["158.0.1.2"])?.kind).toBe("arrived");
    expect(standing(view({ stage: "installed" }), { stage: "ready", version: "0.2.0" }, false, ["158.0.1.2"])?.kind).toBe("ready");
  });
});

describe("the details", () => {
  it("count megabytes in the language of the window", () => {
    expect([megabytes(5.25 * MB, "en"), megabytes(5.25 * MB, "ru"), megabytes(210.4 * MB, "en")]).toEqual(["5.3", "5,3", "210"]);
  });

  it("tell the time left once there is a speed", () => {
    const amount = { done: 10 * MB, total: 210 * MB };
    expect(minutesLeft(amount, null)).toBeNull();
    expect(minutesLeft(amount, MB)).toBe(3);
    expect(minutesLeft(amount, 10 * MB)).toBe(0);
  });
});
