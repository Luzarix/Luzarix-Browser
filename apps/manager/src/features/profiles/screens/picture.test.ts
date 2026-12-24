import { describe, expect, it } from "vitest";
import { readPicture } from "./picture";

function bytes(width: number, height: number, seen: number, pixels: number): ArrayBuffer {
  const buffer = new ArrayBuffer(16 + pixels * 4);
  const view = new DataView(buffer);
  view.setUint32(0, width, true);
  view.setUint32(4, height, true);
  view.setBigUint64(8, BigInt(seen), true);
  return buffer;
}

describe("readPicture", () => {
  it("reads size, frame count and pixels", () => {
    const picture = readPicture(bytes(3, 2, 7, 6));
    expect(picture).toMatchObject({ width: 3, height: 2, seen: 7 });
    expect(picture?.rgba.length).toBe(24);
  });

  it("refuses an empty or cut answer", () => {
    expect(readPicture(new ArrayBuffer(0))).toBeNull();
    expect(readPicture(bytes(3, 2, 1, 5))).toBeNull();
  });
});
