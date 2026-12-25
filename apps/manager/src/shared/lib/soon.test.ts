import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { soon } from "./soon";

describe("soon", () => {
  beforeEach(() => void vi.useFakeTimers());
  afterEach(() => void vi.useRealTimers());

  it("runs once for many calls, and again for a later one", () => {
    const work = vi.fn();
    const { ask } = soon(work, 800);
    ask();
    ask();
    vi.advanceTimersByTime(800);
    expect(work).toHaveBeenCalledTimes(1);
    ask();
    vi.advanceTimersByTime(800);
    expect(work).toHaveBeenCalledTimes(2);
  });

  it("keeps up with calls that never pause", () => {
    const work = vi.fn();
    const { ask } = soon(work, 800);
    for (let at = 0; at < 4000; at += 100) {
      ask();
      vi.advanceTimersByTime(100);
    }
    expect(work).toHaveBeenCalledTimes(5);
  });

  it("does not run once it is cancelled", () => {
    const work = vi.fn();
    const { ask, cancel } = soon(work, 800);
    ask();
    cancel();
    vi.advanceTimersByTime(2000);
    expect(work).not.toHaveBeenCalled();
  });
});
