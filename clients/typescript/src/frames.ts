// WebSocket frames (RFC 6455) as a client writes and reads them. Node's own WebSocket cannot pin a certificate, so
// the network endpoint is spoken here (remote.ts).

import { randomBytes } from 'node:crypto';

export const TEXT = 1;
export const CLOSE = 8;
export const PING = 9;
export const PONG = 10;

/** A message longer than this is not the service's. */
const LONGEST = 16 << 20;

/** One whole frame, masked as a client must. */
export function encodeFrame(opcode: number, payload: Uint8Array): Buffer {
  const size = payload.length;
  const extended = size < 126 ? 0 : size < 65536 ? 2 : 8;
  const frame = Buffer.alloc(2 + extended + 4 + size);
  frame[0] = 0x80 | opcode;
  frame[1] = 0x80 | (extended === 0 ? size : extended === 2 ? 126 : 127);
  if (extended === 2) {
    frame.writeUInt16BE(size, 2);
  } else if (extended === 8) {
    frame.writeBigUInt64BE(BigInt(size), 2);
  }
  const mask = randomBytes(4);
  mask.copy(frame, 2 + extended);
  const start = 6 + extended;
  for (let i = 0; i < size; i++) {
    frame[start + i] = payload[i]! ^ mask[i & 3]!;
  }
  return frame;
}

export interface Frame {
  opcode: number;
  payload: Buffer;
}

/** Turns the bytes of the service into whole messages and control frames; throws on what no service sends. */
export class FrameReader {
  private chunks: Buffer[] = [];
  private size = 0;
  /** The parts of a message in several frames. */
  private parts: Buffer[] = [];
  private partsSize = 0;
  private opcode = 0;

  /** The frames completed by `chunk`. */
  push(chunk: Buffer): Frame[] {
    this.chunks.push(chunk);
    this.size += chunk.length;
    const frames: Frame[] = [];
    for (let frame = this.next(); frame !== undefined; frame = this.next()) {
      if (frame) {
        frames.push(frame);
      }
    }
    return frames;
  }

  /** The first `count` bytes, left where they are; undefined while there are fewer. */
  private peek(count: number): Buffer | undefined {
    if (this.size < count) {
      return undefined;
    }
    if (this.chunks[0]!.length < count) {
      this.chunks = [Buffer.concat(this.chunks)];
    }
    return this.chunks[0]!.subarray(0, count);
  }

  /** The next frame, `null` for a part of a message, undefined while it is not whole. */
  private next(): Frame | null | undefined {
    const head = this.peek(2);
    if (!head) {
      return undefined;
    }
    const [first, second] = [head[0]!, head[1]!];
    if (first & 0x70 || second & 0x80) {
      throw new Error('not a WebSocket frame of a service');
    }
    const short = second & 0x7f;
    const start = short < 126 ? 2 : short === 126 ? 4 : 10;
    const header = this.peek(start);
    if (!header) {
      return undefined;
    }
    const size = short < 126 ? short : short === 126 ? header.readUInt16BE(2) : Number(header.readBigUInt64BE(2));
    if (this.partsSize + size > LONGEST) {
      throw new Error('a message larger than the service sends');
    }
    const whole = this.peek(start + size);
    if (!whole) {
      return undefined;
    }
    const payload = whole.subarray(start);
    this.chunks[0] = this.chunks[0]!.subarray(whole.length);
    this.size -= whole.length;
    return this.assemble(first & 0x0f, (first & 0x80) !== 0, payload);
  }

  private assemble(opcode: number, final: boolean, payload: Buffer): Frame | null {
    if (opcode >= CLOSE) {
      return { opcode, payload };
    }
    if ((opcode === 0) !== (this.parts.length > 0)) {
      throw new Error('frames of a message out of order');
    }
    if (opcode !== 0) {
      this.opcode = opcode;
    }
    this.parts.push(payload);
    this.partsSize += payload.length;
    if (!final) {
      return null;
    }
    const message = { opcode: this.opcode, payload: this.parts.length === 1 ? payload : Buffer.concat(this.parts) };
    this.parts = [];
    this.partsSize = 0;
    return message;
  }
}
