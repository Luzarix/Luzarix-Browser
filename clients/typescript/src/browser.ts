// Client library of Luzarix Browser for web pages: the same `Client`, over the service's network endpoint. The user
// turns it on and allows the page's origin in the settings of the service (docs/guides/remote-access.md).
//
//   import { Client } from '@luzarix/browser';
//   const browser = await Client.connect({ url: 'ws://127.0.0.1:9222', token, events: ['profile.*'] });

import { Client as Session, type SessionOptions } from './client.ts';
import type { RemoteAddress } from './transport.ts';
import { openWebSocket } from './web-socket.ts';

export type ConnectOptions = SessionOptions & RemoteAddress;

export class Client extends Session {
  static async connect(options: ConnectOptions): Promise<Client> {
    return Client.over(await openWebSocket(options.url), options);
  }
}

export { type Group } from './client.ts';
export { type ServiceEvent } from './connection.ts';
export { ApiError, ConnectionClosed, ServiceUnavailable, isKind, type ErrorKind } from './errors.ts';
export { API_VERSION, Methods, Events, type MethodName, type EventName } from './methods.ts';
// Params, results, event payloads (`EventParams`) and the groups of `Client.api` (`Api`).
export type * from './types/index.ts';
