// One connection to the service: JSON-RPC 2.0 messages, requests matched by `id` (they may be pipelined and answered in
// any order), events delivered to listeners (docs/reference/api.md "Envelope").

import { ConnectionClosed, fromErrorObject } from './errors.ts';
import { MAX_MESSAGE_BYTES, type Transport } from './transport.ts';

/** A notification of the service: `name` is the method (`profile.state`), `params` its payload. */
export interface ServiceEvent {
  name: string;
  params: Record<string, unknown>;
}

interface Waiting {
  resolve: (value: unknown) => void;
  reject: (reason: Error) => void;
}

/** Whether a message is over the limit; most are far too short to count their bytes. */
function isTooLong(message: string): boolean {
  return message.length * 3 > MAX_MESSAGE_BYTES && new TextEncoder().encode(message).length > MAX_MESSAGE_BYTES;
}

export class Connection {
  private nextId = 1;
  private readonly waiting = new Map<number, Waiting>();
  private readonly listeners = new Set<(event: ServiceEvent) => void>();
  private reason: Error | undefined;

  private readonly transport: Transport;

  constructor(transport: Transport) {
    this.transport = transport;
    transport.listen({
      message: (text) => this.dispatch(text),
      closed: (reason) => this.finish(new ConnectionClosed(reason)),
    });
  }

  get closed(): boolean {
    return this.reason !== undefined;
  }

  /** Sends a request and resolves with its `result`; an error answer rejects with an `ApiError`. */
  call(method: string, params: object = {}, requestId?: string): Promise<unknown> {
    if (this.reason) {
      return Promise.reject(this.reason);
    }
    const id = this.nextId++;
    const message: Record<string, unknown> = { jsonrpc: '2.0', id, method, params };
    if (requestId) {
      message.request_id = requestId;
    }
    const text = JSON.stringify(message);
    if (isTooLong(text)) {
      return Promise.reject(new RangeError(`the request is larger than ${MAX_MESSAGE_BYTES} bytes`));
    }
    return new Promise((resolve, reject) => {
      this.waiting.set(id, { resolve, reject });
      this.transport.send(text).catch((problem: Error) => {
        this.waiting.delete(id);
        reject(new ConnectionClosed(`could not write: ${problem.message}`));
      });
    });
  }

  /** Listens to every event; the returned function stops it. */
  onEvent(listener: (event: ServiceEvent) => void): () => void {
    this.listeners.add(listener);
    return () => this.listeners.delete(listener);
  }

  close(): Promise<void> {
    this.finish(new ConnectionClosed('the connection was closed'));
    return this.transport.close();
  }

  private dispatch(text: string): void {
    let message: { id?: number; method?: string; params?: Record<string, unknown>; result?: unknown; error?: object };
    try {
      message = JSON.parse(text);
    } catch {
      return;
    }
    if (message.id === undefined || message.id === null) {
      const event = { name: message.method ?? '', params: message.params ?? {} };
      this.listeners.forEach((listener) => listener(event));
      return;
    }
    const waiting = this.waiting.get(message.id);
    if (!waiting) {
      return;
    }
    this.waiting.delete(message.id);
    if (message.error) {
      waiting.reject(fromErrorObject(message.error));
    } else {
      waiting.resolve(message.result);
    }
  }

  private finish(reason: Error): void {
    if (this.reason) {
      return;
    }
    this.reason = reason;
    this.waiting.forEach((waiting) => waiting.reject(reason));
    this.waiting.clear();
    this.listeners.forEach((listener) => listener({ name: 'session.closed', params: {} }));
    this.listeners.clear();
  }
}
