// Which `lbd` a client starts.

import assert from 'node:assert/strict';
import { mkdirSync, mkdtempSync, rmSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { test } from 'node:test';

import { ServiceUnavailable } from '../src/errors.ts';
import { lbdPath } from '../src/launch.ts';

test('the installed service is found when nothing names one', { skip: process.platform !== 'win32' }, () => {
  const folder = mkdtempSync(join(tmpdir(), 'lb-launch-'));
  try {
    const env = { PATH: folder, LOCALAPPDATA: folder };
    assert.throws(() => lbdPath(env), ServiceUnavailable);
    const home = join(folder, 'Programs', 'Luzarix Browser');
    mkdirSync(home, { recursive: true });
    writeFileSync(join(home, 'lbd.exe'), '');
    assert.equal(lbdPath(env), join(home, 'lbd.exe'));
    assert.equal(lbdPath({ ...env, LB_LBD: 'elsewhere' }), 'elsewhere');
  } finally {
    rmSync(folder, { recursive: true, force: true });
  }
});
