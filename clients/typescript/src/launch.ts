// Starting the service when none runs (docs/reference/api.md "Transport"): `lbd` detached from this process, so it
// outlives the client; a second `lbd` finds the endpoint taken and exits.

import { spawn } from 'node:child_process';
import { delimiter, join } from 'node:path';
import { existsSync } from 'node:fs';

import { ServiceUnavailable } from './errors.ts';

export const LBD_VARIABLE = 'LB_LBD';

/** The `lbd` to start: `LB_LBD`, else the one on the PATH. */
export function lbdPath(env: NodeJS.ProcessEnv = process.env): string {
  if (env[LBD_VARIABLE]) {
    return env[LBD_VARIABLE];
  }
  const name = process.platform === 'win32' ? 'lbd.exe' : 'lbd';
  const found = (env.PATH ?? '').split(delimiter).map((folder) => join(folder, name)).find((path) => existsSync(path));
  if (!found) {
    throw new ServiceUnavailable(`lbd is not on the PATH (set ${LBD_VARIABLE} to its path)`);
  }
  return found;
}

/** Starts `program` with no console and no ties to this process. */
export function startDetached(program: string): void {
  if (!existsSync(program)) {
    throw new ServiceUnavailable(`${program} does not exist`);
  }
  const child = spawn(program, [], { detached: true, stdio: 'ignore', windowsHide: true });
  child.on('error', () => {});
  child.unref();
}
