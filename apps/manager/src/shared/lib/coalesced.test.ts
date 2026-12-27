import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { coalesced } from "./coalesced";

describe("coalesced", () => {
  beforeEach(() => void vi.useFakeTimers());
  afterEach(() => void vi.useRealTimers());

  it("loads at once, and once more for everything that comes meanwhile", async () => {
    const load = vi.fn(() => new Promise<void>((resolve) => setTimeout(resolve, 100)));
    const follow = coalesced(load);
    for (let number = 0; number < 1000; number += 1) follow();
    expect(load).toHaveBeenCalledTimes(1);
    await vi.advanceTimersByTimeAsync(10_000);
    expect(load).toHaveBeenCalledTimes(2);
  });

  it("loads again for a change after the last load, and after a load that failed", async () => {
    const load = vi.fn(() => Promise.reject(new Error("no service")));
    const follow = coalesced(load);
    follow();
    await vi.advanceTimersByTimeAsync(1000);
    follow();
    expect(load).toHaveBeenCalledTimes(2);
    await vi.advanceTimersByTimeAsync(1000);
    expect(load).toHaveBeenCalledTimes(2);
  });
});
