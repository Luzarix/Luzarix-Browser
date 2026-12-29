// Where the service listens (docs/reference/api.md "Transport"): a named pipe per user on Windows, a socket in the data
// folder on macOS; `LB_API_ENDPOINT` names another endpoint (tests, a second service for development). A portable copy of
// the program has an endpoint of its own: it is meant when the `lbd` this client would start belongs to one.

import { execFileSync } from 'node:child_process';
import { createHash } from 'node:crypto';
import { existsSync, realpathSync } from 'node:fs';
import { homedir } from 'node:os';
import { dirname, join } from 'node:path';

import { ServiceUnavailable } from './errors.ts';
import { lbdPath } from './launch.ts';

export const ENDPOINT_VARIABLE = 'LB_API_ENDPOINT';
export const DATA_DIR_VARIABLE = 'LB_DATA_DIR';
const PRODUCT_FOLDER = 'Luzarix Browser';
const PORTABLE_FOLDER = 'Luzarix Browser Data';

let userSid: string | undefined;

/** The string SID of the current user (Windows): `whoami /user` knows it without a native module. */
export function currentUserSid(): string {
  if (!userSid) {
    // The system's own whoami.exe: a shell may put another `whoami` first on the PATH.
    const whoami = join(process.env.SystemRoot ?? 'C:\\Windows', 'System32', 'whoami.exe');
    const row = execFileSync(whoami, ['/user', '/fo', 'csv', '/nh'], { encoding: 'utf8', windowsHide: true });
    const sid = row.trim().split(',')[1]?.replace(/"/g, '');
    if (!sid) {
      throw new Error(`could not read the user's SID from: ${row}`);
    }
    userSid = sid;
  }
  return userSid;
}

/** The data folder beside the `lbd` this client would start, when its copy is portable. */
function portableData(env: NodeJS.ProcessEnv): string | undefined {
  if (env[DATA_DIR_VARIABLE]) {
    return undefined;
  }
  try {
    const folder = join(dirname(lbdPath(env)), PORTABLE_FOLDER);
    return existsSync(folder) ? folder : undefined;
  } catch (error) {
    if (error instanceof ServiceUnavailable) {
      return undefined;
    }
    throw error;
  }
}

/** What tells a portable copy from every other: the start of a hash of its data folder's real path. */
function portableCopy(data: string): string {
  return createHash('sha256').update(realpathSync.native(data), 'utf8').digest('hex').slice(0, 16);
}

/** The service's data folder (`LB_DATA_DIR` moves it). */
export function dataDir(env: NodeJS.ProcessEnv = process.env): string {
  const explicit = env[DATA_DIR_VARIABLE] || portableData(env);
  if (explicit) {
    return explicit;
  }
  if (process.platform === 'win32') {
    return join(env.LOCALAPPDATA ?? join(homedir(), 'AppData', 'Local'), PRODUCT_FOLDER);
  }
  return join(homedir(), 'Library', 'Application Support', PRODUCT_FOLDER);
}

/** The endpoint of the service API `lba/1` for the current user. */
export function apiEndpoint(env: NodeJS.ProcessEnv = process.env): string {
  if (env[ENDPOINT_VARIABLE]) {
    return env[ENDPOINT_VARIABLE];
  }
  if (process.platform === 'win32') {
    const user = `\\\\.\\pipe\\luzarix-browser-${currentUserSid()}`;
    const portable = portableData(env);
    return portable ? `${user}-${portableCopy(portable)}` : user;
  }
  return join(dataDir(env), 'lbd.sock');
}
