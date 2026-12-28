import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { lifetime } from "./lifetime";

describe("lifetime", () => {
  beforeEach(() => void vi.useFakeTimers());
  afterEach(() => void vi.useRealTimers());

  it("ends once, after its time", () => {
    const end = vi.fn();
    lifetime(12_000, end);
    vi.advanceTimersByTime(11_999);
    expect(end).not.toHaveBeenCalled();
    vi.advanceTimersByTime(20_000);
    expect(end).toHaveBeenCalledTimes(1);
  });

  it("stays as long as it is held, and then for what was left", () => {
    const end = vi.fn();
    const life = lifetime(12_000, end);
    vi.advanceTimersByTime(4000);
    life.hold();
    life.hold();
    vi.advanceTimersByTime(60_000);
    expect(end).not.toHaveBeenCalled();
    life.release();
    life.release();
    vi.advanceTimersByTime(7999);
    expect(end).not.toHaveBeenCalled();
    vi.advanceTimersByTime(1);
    expect(end).toHaveBeenCalledTimes(1);
  });

  it("does not go the moment it is let go", () => {
    const end = vi.fn();
    const life = lifetime(3500, end);
    vi.advanceTimersByTime(3400);
    life.hold();
    life.release();
    vi.advanceTimersByTime(1900);
    expect(end).not.toHaveBeenCalled();
    vi.advanceTimersByTime(100);
    expect(end).toHaveBeenCalledTimes(1);
  });

  it("never ends once it is cancelled", () => {
    const end = vi.fn();
    lifetime(1000, end).cancel();
    vi.advanceTimersByTime(5000);
    expect(end).not.toHaveBeenCalled();
  });
});
