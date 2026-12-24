// The messages of a WebSocket stream of a real service (the fake engine draws the frames, the host encodes them), read
// with the viewer example's own parser.

import assert from 'node:assert/strict';
import { after, before, describe, it } from 'node:test';

import { parseUnit } from '../examples/stream-unit.js';
import { binaries, TestService } from './harness.ts';

const built = binaries();

/** The `config` and the first units of a stream. */
function receive(address: string, units: number): Promise<{ config: any; units: ReturnType<typeof parseUnit>[] }> {
  return new Promise((resolve, reject) => {
    const socket = new WebSocket(address);
    socket.binaryType = 'arraybuffer';
    const got: ReturnType<typeof parseUnit>[] = [];
    let config: unknown;
    const timer = setTimeout(() => reject(new Error(`${got.length} units in 20 s`)), 20_000);
    socket.onerror = () => reject(new Error('the stream refused the viewer'));
    socket.onmessage = ({ data }) => {
      if (typeof data === 'string') {
        config = JSON.parse(data);
      } else if (got.push(parseUnit(data as ArrayBuffer)) === units) {
        clearTimeout(timer);
        socket.close();
        resolve({ config, units: got });
      }
    };
  });
}

describe('a video stream', { skip: !built || process.platform !== 'win32' }, () => {
  let service: TestService;

  before(async () => {
    service = new TestService(built!);
    await service.start();
  });
  after(() => service.stop());

  it('gives the viewer a config and Annex-B units from a key frame on', async () => {
    const client = await service.connect(['profile.*']);
    try {
      await client.api.profiles.create({ meta: { name: 'Stream' } });
      await client.api.profiles.start({ profile: 'Stream' });
      await client.waitEvent('profile.state', (p) => p.status === 'running', 60_000);
      await client.api.pages.open({ profile: 'Stream', url: 'https://example.com/' });
      const stream = await client.api.stream.start({ profile: 'Stream', to: 'websocket', fps: 30 });
      const { config, units } = await receive(stream.url!, 3);
      assert.equal(config.type, 'config');
      assert.match(config.codec, /^avc1\./);
      assert.deepEqual([config.width, config.height], [640, 360]);
      assert.ok(units[0].key, 'the first unit is a key frame');
      assert.deepEqual([...units[0].data.subarray(0, 4)], [0, 0, 0, 1]);
      assert.equal(units[1].index, units[0].index + 1);
      assert.ok(units[2].timestamp > units[0].timestamp);
      await client.api.stream.stop({ profile: 'Stream', stream: stream.stream });
      await client.api.profiles.stop({ profile: 'Stream', force: true });
    } finally {
      await client.close();
    }
  });
});
