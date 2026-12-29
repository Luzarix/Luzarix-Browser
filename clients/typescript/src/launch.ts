// Starting the service when none runs (docs/reference/api.md "Transport"): `lbd` detached from this process, so it
// outlives the client; a second `lbd` finds the endpoint taken and exits.

import { spawn } from 'node:child_process';
import { delimiter, join } from 'node:path';
import { existsSync } from 'node:fs';

import { ServiceUnavailable } from './errors.ts';

export const LBD_VARIABLE = 'LB_LBD';

/** The `lbd` in the installer's default folder (Windows), if the program is installed there. */
function installedLbd(env: NodeJS.ProcessEnv): string | undefined {
  if (process.platform !== 'win32' || !env.LOCALAPPDATA) {
    return undefined;
  }
  const program = join(env.LOCALAPPDATA, 'Programs', 'Luzarix Browser', 'lbd.exe');
  return existsSync(program) ? program : undefined;
}

/** The `lbd` to start: `LB_LBD`, else the one on the PATH, else the installed one. */
export function lbdPath(env: NodeJS.ProcessEnv = process.env): string {
  if (env[LBD_VARIABLE]) {
    return env[LBD_VARIABLE];
  }
  const name = process.platform === 'win32' ? 'lbd.exe' : 'lbd';
  const found = (env.PATH ?? '').split(delimiter).map((folder) => join(folder, name)).find((path) => existsSync(path))
    ?? installedLbd(env);
  if (!found) {
    throw new ServiceUnavailable(`Luzarix Browser is not installed in its default folder (set ${LBD_VARIABLE} to its lbd)`);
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
