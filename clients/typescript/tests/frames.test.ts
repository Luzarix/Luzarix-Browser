// WebSocket frames: every length form, messages in parts, control frames between them, bytes in any portions.

import assert from 'node:assert/strict';
import { describe, it } from 'node:test';

import { CLOSE, FrameReader, PING, TEXT, encodeFrame } from '../src/frames.ts';

/** A frame as a service writes it: not masked. */
function served(opcode: number, payload: Buffer, final = true): Buffer {
  const size = payload.length;
  const head = Buffer.alloc(size < 126 ? 2 : size < 65536 ? 4 : 10);
  head[0] = (final ? 0x80 : 0) | opcode;
  head[1] = size < 126 ? size : size < 65536 ? 126 : 127;
  if (head.length === 4) {
    head.writeUInt16BE(size, 2);
  } else if (head.length === 10) {
    head.writeBigUInt64BE(BigInt(size), 2);
  }
  return Buffer.concat([head, payload]);
}

describe('WebSocket frames', () => {
  it('are masked by the client and hold the payload', () => {
    for (const size of [0, 1, 125, 126, 65535, 65536]) {
      const payload = Buffer.alloc(size, 'ab');
      const frame = encodeFrame(TEXT, payload);
      assert.equal(frame[0], 0x81);
      assert.equal(frame[1]! & 0x80, 0x80);
      const start = frame.length - size;
      const mask = frame.subarray(start - 4, start);
      const plain = Buffer.from(frame.subarray(start).map((byte, i) => byte ^ mask[i & 3]!));
      assert.ok(plain.equals(payload), `${size} bytes`);
    }
  });

  it('are read whole from any portions', () => {
    const texts = ['', 'short', 'x'.repeat(126), 'y'.repeat(70_000)];
    const bytes = Buffer.concat(texts.map((text) => served(TEXT, Buffer.from(text))));
    for (const portion of [1, 7, 4096, bytes.length]) {
      const reader = new FrameReader();
      const read: string[] = [];
      for (let at = 0; at < bytes.length; at += portion) {
        read.push(...reader.push(bytes.subarray(at, at + portion)).map((frame) => frame.payload.toString()));
      }
      assert.deepEqual(read, texts, `portions of ${portion}`);
    }
  });

  it('put a message in parts together, with a ping between them', () => {
    const reader = new FrameReader();
    const frames = reader.push(Buffer.concat([
      served(TEXT, Buffer.from('one '), false), served(PING, Buffer.from('?')), served(0, Buffer.from('two '), false),
      served(0, Buffer.from('three')), served(CLOSE, Buffer.from([0x03, 0xe9])),
    ]));
    assert.deepEqual(frames.map((frame) => frame.opcode), [PING, TEXT, CLOSE]);
    assert.equal(frames[1]!.payload.toString(), 'one two three');
  });

  it('of no service are an error', () => {
    const masked = encodeFrame(TEXT, Buffer.from('x'));
    assert.throws(() => new FrameReader().push(masked), /not a WebSocket frame/);
    assert.throws(() => new FrameReader().push(served(0, Buffer.from('x'))), /out of order/);
    const huge = Buffer.from([0x81, 127, 0, 0, 1, 0, 0, 0, 0, 0]);
    assert.throws(() => new FrameReader().push(huge), /larger/);
  });
});
