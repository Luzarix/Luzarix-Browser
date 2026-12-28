// Where the service listens (docs/reference/api.md "Transport"): a named pipe per user on Windows, a socket in the data
// folder on macOS; `LB_API_ENDPOINT` names another endpoint (tests, a second service for development).

import { execFileSync } from 'node:child_process';
import { homedir } from 'node:os';
import { join } from 'node:path';

export const ENDPOINT_VARIABLE = 'LB_API_ENDPOINT';
export const DATA_DIR_VARIABLE = 'LB_DATA_DIR';
const PRODUCT_FOLDER = 'Luzarix Browser';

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

/** The service's data folder (`LB_DATA_DIR` moves it). */
export function dataDir(env: NodeJS.ProcessEnv = process.env): string {
  if (env[DATA_DIR_VARIABLE]) {
    return env[DATA_DIR_VARIABLE];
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
    return `\\\\.\\pipe\\luzarix-browser-${currentUserSid()}`;
  }
  return join(dataDir(env), 'lbd.sock');
}
