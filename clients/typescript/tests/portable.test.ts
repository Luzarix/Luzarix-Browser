// A portable copy of the program: the client starts its `lbd` and talks to that one, not to the user's.

import assert from 'node:assert/strict';
import { copyFileSync, mkdirSync, mkdtempSync, realpathSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { test } from 'node:test';

import { Client } from '../src/index.ts';
import { binaries } from './harness.ts';

const built = binaries();

test('a portable copy has a service of its own', { skip: !built || process.platform !== 'win32' }, async () => {
  delete process.env.LB_DATA_DIR;
  delete process.env.LB_API_ENDPOINT;
  const copy = join(realpathSync.native(mkdtempSync(join(tmpdir(), 'lb-portable-'))), 'Browser ä');
  const data = join(copy, 'Luzarix Browser Data');
  mkdirSync(data, { recursive: true });
  copyFileSync(built!.lbd, join(copy, 'lbd.exe'));
  Object.assign(process.env, { LB_LBD: join(copy, 'lbd.exe'), LB_GEO_OFFLINE: '1' });
  const client = await Client.connect({ client: 'ts-tests-portable/1.0' });
  assert.equal((await client.api.service.info()).data_dir, data);
  await client.api.service.shutdown({});
  await client.close();
});
