// One binary message of a video stream (docs/reference/frames.md, "Video stream"): a 16-byte header, then one Annex-B
// access unit. Plain JavaScript: the browser loads this file as it is, and the tests read the service's messages with
// it.

export const UNIT_HEADER_BYTES = 16;

/** @param {ArrayBuffer} message */
export function parseUnit(message) {
  const header = new DataView(message, 0, UNIT_HEADER_BYTES);
  if (header.getUint8(0) !== 1) {
    throw new Error(`unknown unit version ${header.getUint8(0)}`);
  }
  return {
    key: (header.getUint8(1) & 1) !== 0,
    /** Units of the stream before this one: a gap means the viewer missed some. */
    index: header.getUint32(4, true),
    /** Microseconds from the stream's first frame. */
    timestamp: Number(header.getBigUint64(8, true)),
    data: new Uint8Array(message, UNIT_HEADER_BYTES),
  };
}
