/** What the address box takes: an address as typed, or words to search for. */

/** `example.com` → `https://example.com/`; a full http(s) address as it is; anything else is searched for. */
export function addressOf(text: string): string {
  const typed = text.trim();
  if (/^https?:\/\//i.test(typed)) return typed;
  if (/^[\w-]+(\.[\w-]+)+(:\d+)?(\/\S*)?$/.test(typed)) return `https://${typed}`;
  return `https://www.google.com/search?q=${encodeURIComponent(typed)}`;
}

/** The largest rectangle of `frame`'s proportions centred in `slot` (CSS pixels of the window). */
export function fitted(slot: { x: number; y: number; width: number; height: number }, frame: [number, number]) {
  const [frameWidth, frameHeight] = frame;
  if (frameWidth <= 0 || frameHeight <= 0 || slot.width <= 0 || slot.height <= 0) return slot;
  const scale = Math.min(slot.width / frameWidth, slot.height / frameHeight);
  const width = Math.floor(frameWidth * scale);
  const height = Math.floor(frameHeight * scale);
  return { x: slot.x + Math.floor((slot.width - width) / 2), y: slot.y + Math.floor((slot.height - height) / 2), width, height };
}

/** What the address box shows of a page: nothing for a blank page or the browser's own new tab. */
export function shownAddress(url: string): string {
  return /^(about:blank|chrome:\/\/(newtab|new-tab-page)\/?)?$/.test(url) ? "" : url;
}

/** The file name of a picture of `url` taken at `at` (local time): `example.com 2026-12-23 14-05-09.png`. */
export function pictureName(url: string, at: Date): string {
  const host = /^https?:\/\/([^/:?#]+)/i.exec(url)?.[1] ?? "page";
  const two = (value: number) => String(value).padStart(2, "0");
  const day = `${at.getFullYear()}-${two(at.getMonth() + 1)}-${two(at.getDate())}`;
  return `${host} ${day} ${two(at.getHours())}-${two(at.getMinutes())}-${two(at.getSeconds())}.png`;
}
