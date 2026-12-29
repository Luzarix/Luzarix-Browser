// The client: calls by group and events of one session, over any transport. How it connects is the matter of the entry:
// node.ts (the local endpoint, the network) and browser.ts (the network).

import { Connection, type ServiceEvent } from './connection.ts';
import { API_VERSION, Methods } from './methods.ts';
import type { Transport } from './transport.ts';
import type { Api } from './types/index.ts';

/** A group of the API as an object: `client.profiles.start({ profile: 'Shop' })` calls `profiles.start`. */
export type Group = { [name: string]: Group & ((params?: object) => Promise<any>) };

export interface SessionOptions {
  /** `name/version`; the name is recorded as the creator of the profiles this client creates. */
  client?: string;
  /** Events to receive: exact names (`profile.state`) or groups (`page.*`). */
  events?: string[];
  /** Token for remote access (docs/reference/api.md "Session"); none on the local endpoint. */
  token?: string;
}

const KNOWN = new Set<string>(Methods);

function groupOf(call: (method: string, params: object) => Promise<unknown>, prefix: string): Group {
  const target = ((params: object = {}) => call(prefix, params)) as Group & ((params?: object) => Promise<any>);
  return new Proxy(target, {
    get(_, name) {
      if (typeof name !== 'string' || name === 'then') {
        return undefined;
      }
      const path = prefix ? `${prefix}.${name}` : name;
      if (KNOWN.has(path) || [...KNOWN].some((method) => method.startsWith(`${path}.`))) {
        return groupOf(call, path);
      }
      throw new TypeError(`lba/1 has no method or group \`${path}\``);
    },
  });
}

export class Client {
  /** The result of `session.hello`: the chosen version, the service, the methods and events it offers. */
  readonly hello: { version: string; service: string; client: string; methods: string[]; events: string[] };
  /** The groups of the API: `profiles`, `pages`, `tracer`, ... */
  readonly api: Api;

  private readonly connection: Connection;

  protected constructor(connection: Connection, hello: Client['hello']) {
    this.connection = connection;
    this.hello = hello;
    // The proxy answers to the names of the generated table, which are the members of `Api`.
    this.api = groupOf((method, params) => connection.call(method, params), '') as unknown as Api;
  }

  /** Opens the session over a connected transport. */
  static async over(transport: Transport, options: SessionOptions = {}): Promise<Client> {
    const connection = new Connection(transport);
    const params: Record<string, unknown> = {
      client: options.client ?? 'luzarix-browser-ts/0.1.0', versions: [API_VERSION], events: options.events ?? [],
    };
    if (options.token) {
      params.token = options.token;
    }
    try {
      return new this(connection, (await connection.call('session.hello', params)) as Client['hello']);
    } catch (problem) {
      await connection.close();
      throw problem;
    }
  }

  /** Calls `method` by name (a method a newer service has than this library's table knows). */
  call(method: string, params: object = {}, requestId?: string): Promise<any> {
    return this.connection.call(method, params, requestId);
  }

  /** Listens to every event of the session; the returned function stops it. */
  onEvent(listener: (event: ServiceEvent) => void): () => void {
    return this.connection.onEvent(listener);
  }

  /** The first event called `name` whose params pass `where`, after `timeoutMs` a rejection. */
  waitEvent(name: string, where: (params: Record<string, unknown>) => boolean = () => true, timeoutMs = 30_000):
    Promise<ServiceEvent> {
    return new Promise((resolve, reject) => {
      const stop = this.connection.onEvent((event) => {
        if (event.name === 'session.closed') {
          clearTimeout(timer);
          stop();
          reject(new Error('the session ended while waiting for ' + name));
        } else if (event.name === name && where(event.params)) {
          clearTimeout(timer);
          stop();
          resolve(event);
        }
      });
      const timer = setTimeout(() => {
        stop();
        reject(new Error(`no ${name} event in ${timeoutMs} ms`));
      }, timeoutMs);
    });
  }

  close(): Promise<void> {
    return this.connection.close();
  }
}
