// Client library of Luzarix Browser: talks to the per-user service `lbd` over the local API `lba/1`
// (docs/reference/api.md).
//
//   import { Client } from '@luzarix/browser';
//   const browser = await Client.connect({ events: ['profile.*', 'page.*'] });
//   await browser.api.profiles.start({ profile: 'Shop' });
//   await browser.waitEvent('profile.state', (p) => p.status === 'running');
//   console.log((await browser.api.tracer.snapshot({ profile: 'Shop', format: 'text' })).text);
//   await browser.close();

export { type Group } from './client.ts';
export { Client, type ConnectOptions } from './node.ts';
export { type ServiceEvent } from './connection.ts';
export { apiEndpoint } from './endpoint.ts';
export { ApiError, ConnectionClosed, ServiceUnavailable, isKind, type ErrorKind } from './errors.ts';
export { API_VERSION, Methods, Events, type MethodName, type EventName } from './methods.ts';
// Params, results, event payloads (`EventParams`) and the groups of `Client.api` (`Api`).
export type * from './types/index.ts';
