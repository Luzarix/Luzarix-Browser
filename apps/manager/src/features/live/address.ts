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
