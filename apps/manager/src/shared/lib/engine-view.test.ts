import { describe, expect, it } from "vitest";
import type { EngineInstallState, InstallStage } from "@/shared/api/engine-types";
import { followed, installError, installPercent, NO_ENGINE_VIEW } from "./engine-view";
import { speedOf } from "./rate";

const MB = 1024 * 1024;
const state = (stage: InstallStage, rest: Partial<EngineInstallState> = {}): EngineInstallState => ({ stage, done_bytes: 0, missing: true, ...rest });
const told = (params: EngineInstallState) => ({ method: "engine.install_state", params: params as unknown as Record<string, unknown> });
const failed = (detail?: string) => told(state("failed", { error: { message: "cannot reach it", data: { kind: "engine_unavailable", detail } } }));
const waits = { method: "profile.state", params: { id: "a", status: "starting", waiting_for: "engine" } };

describe("the engine on its way", () => {
  it("is told in percent once its size is known", () => {
    expect(installPercent(state("downloading", { done_bytes: 43, total_bytes: 100 }))).toBe(43);
    expect(installPercent(state("downloading", { done_bytes: 43 }))).toBeNull();
    expect(installPercent(state("installed", { done_bytes: 100, total_bytes: 100 }))).toBeNull();
  });

  it("has a speed after a second, and none from the stage before", () => {
    let view = NO_ENGINE_VIEW;
    for (const [at, done] of [[0, 0], [500, 2], [1000, 4], [2000, 8]]) view = followed(view, [told(state("downloading", { done_bytes: done * MB }))], at);
    expect(speedOf(view.samples)).toBe(4 * MB);
    expect(followed(view, [told(state("unpacking", { done_bytes: 1 }))], 2100).samples).toEqual([]);
  });

  it("does not change with what other events tell", () => {
    expect(followed(NO_ENGINE_VIEW, [{ method: "profile.state", params: { id: "a", status: "running" } }], 0)).toBe(NO_ENGINE_VIEW);
  });
});

describe("an engine that does not come", () => {
  it("is told once, and again to somebody who waits for it", () => {
    const first = followed(NO_ENGINE_VIEW, [failed("engine_download")], 0);
    expect(first.failures).toBe(1);
    const later = followed(first, [told(state("checking")), failed("engine_download")], 0);
    expect(later.failures).toBe(1);
    const asked = followed(later, [waits, told(state("checking")), failed("engine_download")], 0);
    expect([asked.failures, asked.wanted]).toEqual([2, false]);
    expect(installError(asked.state)).toEqual({ kind: "engine_unavailable", message: "cannot reach it", detail: "engine_download" });
  });

  it("is no failure when somebody ended the download", () => {
    const view = followed(NO_ENGINE_VIEW, [waits, failed("cancelled")], 0);
    expect([view.failures, installError(view.state)]).toEqual([0, null]);
  });
});
