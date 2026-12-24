/** The loop behind the grid: once a second it tells which cards are on screen and draws their new pictures. Cards that
 * are not on screen, a hidden screen and a hidden window keep nothing open. */

import { thumbsApi, type ThumbInfo } from "@/shared/api/thumbs";
import { readPicture } from "./picture";

const PERIOD_MS = 1000;
/** Cards scrolled into view together are asked for once. */
const SETTLE_MS = 80;
/** A new delivery has its first picture a moment later: it is asked for at this pace, a few times. */
const FIRST_MS = 150;
const FIRST_TRIES = 8;

interface Card {
  canvas: HTMLCanvasElement;
  visible: boolean;
  feed: string | null;
  seen: number;
  /** How many more times the first picture of the delivery is asked for quickly. */
  tries: number;
}

export class Feed {
  private readonly cards = new Map<string, Card>();
  private readonly elements = new Map<Element, string>();
  private readonly observer: IntersectionObserver;
  private timer: ReturnType<typeof setTimeout> | undefined;
  private busy = false;
  private asked = false;
  private stopped = false;

  constructor(private readonly onInfo: (info: ThumbInfo[]) => void) {
    this.observer = new IntersectionObserver((entries) => {
      for (const entry of entries) {
        const card = this.cards.get(this.elements.get(entry.target) ?? "");
        if (card) card.visible = entry.isIntersecting;
      }
      this.schedule(SETTLE_MS);
    });
  }

  /** Takes a card's canvas into the loop; returns how to take it out. */
  add(id: string, canvas: HTMLCanvasElement): () => void {
    this.stopped = false;
    this.cards.set(id, { canvas, visible: false, feed: null, seen: 0, tries: 0 });
    this.elements.set(canvas, id);
    this.observer.observe(canvas);
    return () => {
      this.observer.unobserve(canvas);
      this.elements.delete(canvas);
      this.cards.delete(id);
      this.schedule(SETTLE_MS);
    };
  }

  /** Releases every delivery. */
  stop(): void {
    this.stopped = true;
    clearTimeout(this.timer);
    this.observer.disconnect();
    void thumbsApi.show([]);
  }

  private schedule(delay: number): void {
    if (this.stopped) return;
    clearTimeout(this.timer);
    this.timer = setTimeout(() => void this.round(), delay);
  }

  private async round(): Promise<void> {
    if (this.busy) return this.schedule(SETTLE_MS);
    this.busy = true;
    try {
      const ids = document.hidden ? [] : [...this.cards].filter(([, card]) => card.visible).map(([id]) => id);
      // Nothing on screen twice in a row: nothing to release either.
      if (ids.length > 0 || this.asked) {
        this.asked = ids.length > 0;
        const info = await thumbsApi.show(ids);
        if (this.stopped) return void thumbsApi.show([]);
        this.onInfo(info);
        await Promise.all(info.map((each) => this.draw(each)));
      }
    } catch {
      // The service is away: the next round asks again.
      for (const card of this.cards.values()) card.tries = 0;
    } finally {
      this.busy = false;
      const first = [...this.cards.values()].some((card) => card.visible && card.tries > 0);
      this.schedule(first ? FIRST_MS : PERIOD_MS);
    }
  }

  private async draw({ id, feed }: ThumbInfo): Promise<void> {
    const card = this.cards.get(id);
    if (!card || !feed) return;
    if (card.feed !== feed) {
      card.feed = feed;
      card.seen = 0;
      card.tries = FIRST_TRIES;
    }
    const picture = readPicture(await thumbsApi.picture(id, card.seen));
    card.tries = picture ? 0 : Math.max(0, card.tries - 1);
    if (!picture) return;
    card.seen = picture.seen;
    card.canvas.width = picture.width;
    card.canvas.height = picture.height;
    card.canvas.getContext("2d")?.putImageData(new ImageData(picture.rgba, picture.width, picture.height), 0, 0);
    card.canvas.dataset.frame = String(picture.seen);
  }
}
