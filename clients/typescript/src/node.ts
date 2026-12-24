// The client in Node: the local endpoint of the current user (starting `lbd` when none runs), or a service on the
// network by its address, token and certificate fingerprint.

import { Client as Session, type SessionOptions } from './client.ts';
import { apiEndpoint } from './endpoint.ts';
import { ServiceUnavailable } from './errors.ts';
import { lbdPath, startDetached } from './launch.ts';
import { openLocal } from './local.ts';
import { openRemote } from './remote.ts';
import type { Transport } from './transport.ts';

export interface ConnectOptions extends SessionOptions {
  /** Another endpoint than the current user's (also `LB_API_ENDPOINT`). */
  endpoint?: string;
  /** Start `lbd` when none listens (default true); never with `url`. */
  startService?: boolean;
  /** A service on the network instead: `wss://192.0.2.7:9222`, or `ws://127.0.0.1:9222` on this computer. */
  url?: string;
  /** SHA-256 of that service's certificate, as its settings show it (`AB:CD:…`); needed for its own certificate. */
  fingerprint?: string;
}

const START_TIMEOUT_MS = 10_000;

function pause(milliseconds: number): Promise<void> {
  return new Promise((done) => setTimeout(done, milliseconds));
}

/** Dials, retrying every 100 ms until `milliseconds` pass. */
async function connectWithin(address: string, milliseconds: number): Promise<Transport> {
  const end = Date.now() + milliseconds;
  for (;;) {
    try {
      return await openLocal(address);
    } catch (problem) {
      if (Date.now() >= end) {
        throw problem;
      }
      await pause(100);
    }
  }
}

async function openService(options: ConnectOptions): Promise<Transport> {
  const address = options.endpoint ?? apiEndpoint();
  try {
    return await connectWithin(address, 250);
  } catch {
    if (options.startService === false) {
      throw new ServiceUnavailable(`no service answers at ${address}`);
    }
  }
  startDetached(lbdPath());
  try {
    return await connectWithin(address, START_TIMEOUT_MS);
  } catch {
    throw new ServiceUnavailable(`the service did not come up at ${address}`);
  }
}

export class Client extends Session {
  static async connect(options: ConnectOptions = {}): Promise<Client> {
    const remote = options.url !== undefined;
    return Client.over(await (remote ? openRemote(options.url!, options.fingerprint) : openService(options)), options);
  }
}
