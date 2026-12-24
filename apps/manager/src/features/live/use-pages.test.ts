import { describe, expect, it } from "vitest";
import { oneAtATime } from "./use-pages";

describe("asking for the pages", () => {
  it("asks once more after a call during which something changed, not once per change", async () => {
    let calls = 0;
    const waiting: (() => void)[] = [];
    const ask = oneAtATime(() => {
      calls += 1;
      return new Promise<void>((resolve) => waiting.push(resolve));
    });
    ask();
    ask();
    ask();
    expect(calls).toBe(1);
    waiting.shift()?.();
    await new Promise((resolve) => setTimeout(resolve));
    expect(calls).toBe(2);
    waiting.shift()?.();
    await new Promise((resolve) => setTimeout(resolve));
    expect(calls).toBe(2);
  });
});
