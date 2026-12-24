import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { thumbsApi, type ThumbInfo } from "@/shared/api/thumbs";
import { Feed } from "./feed";

let onScreen: (canvas: HTMLCanvasElement, visible: boolean) => void;

class Observer {
  constructor(callback: (entries: { target: Element; isIntersecting: boolean }[]) => void) {
    onScreen = (target, isIntersecting) => callback([{ target, isIntersecting }]);
  }
  observe() {}
  unobserve() {}
  disconnect() {}
}

const card = (id: string): ThumbInfo => ({ id, title: "", url: "", feed: `feed-${id}` });

describe("Feed", () => {
  beforeEach(() => {
    vi.useFakeTimers();
    vi.stubGlobal("IntersectionObserver", Observer);
    vi.stubGlobal("document", { hidden: false });
  });
  afterEach(() => {
    vi.useRealTimers();
    vi.unstubAllGlobals();
    vi.restoreAllMocks();
  });

  it("asks quickly for the first picture of a new delivery, then once a second", async () => {
    vi.spyOn(thumbsApi, "show").mockImplementation((ids) => Promise.resolve(ids.map(card)));
    const picture = vi.spyOn(thumbsApi, "picture").mockResolvedValue(new ArrayBuffer(0));
    const feed = new Feed(() => undefined);
    const canvas = {} as HTMLCanvasElement;
    feed.add("a", canvas);
    onScreen(canvas, true);
    await vi.advanceTimersByTimeAsync(1000);
    expect(picture.mock.calls.length).toBeGreaterThanOrEqual(5);
    await vi.advanceTimersByTimeAsync(2000);
    const settled = picture.mock.calls.length;
    await vi.advanceTimersByTimeAsync(3000);
    expect(picture.mock.calls.length - settled).toBe(3);
    feed.stop();
  });

  it("asks for nothing when no card is on screen", async () => {
    const show = vi.spyOn(thumbsApi, "show").mockResolvedValue([]);
    const feed = new Feed(() => undefined);
    feed.add("a", {} as HTMLCanvasElement);
    await vi.advanceTimersByTimeAsync(3000);
    expect(show).not.toHaveBeenCalled();
  });
});
