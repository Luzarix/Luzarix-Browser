/** The bytes of one thumbnail: width, height (u32), the frame count (u64), little endian, then RGBA. */

export interface Picture {
  width: number;
  height: number;
  seen: number;
  rgba: Uint8ClampedArray<ArrayBuffer>;
}

const HEADER = 16;

/** Reads a picture; null for an empty or broken answer. */
export function readPicture(bytes: ArrayBuffer): Picture | null {
  if (bytes.byteLength < HEADER) return null;
  const header = new DataView(bytes, 0, HEADER);
  const width = header.getUint32(0, true);
  const height = header.getUint32(4, true);
  if (width === 0 || height === 0 || bytes.byteLength !== HEADER + width * height * 4) return null;
  return { width, height, seen: Number(header.getBigUint64(8, true)), rgba: new Uint8ClampedArray(bytes, HEADER) };
}
