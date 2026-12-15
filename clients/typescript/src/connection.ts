// One connection to the service: JSON-RPC 2.0 lines, requests matched by `id` (they may be pipelined and answered in
// any order), events delivered to listeners and to an async iterator (docs/api.md "Envelope").

import { connect, type Socket } from 'node:net';

import { ConnectionClosed, fromErrorObject } from './errors.ts';

const MAX_MESSAGE_BYTES = 4 << 20;

/** A notification of the service: `name` is the method (`profile.state`), `params` its payload. */
export interface ServiceEvent {
  name: string;
  params: Record<string, unknown>;
}

interface Waiting {
  resolve: (value: unknown) => void;
  reject: (reason: Error) => void;
}

/** Opens the endpoint once; rejects when nothing listens. */
export function openSocket(address: string): Promise<Socket> {
  return new Promise((resolve, reject) => {
    const socket = connect({ path: address });
    socket.once('connect', () => {
      socket.removeAllListeners('error');
      resolve(socket);
    });
    socket.once('error', reject);
  });
}

export class Connection {
  private nextId = 1;
  private readonly waiting = new Map<number, Waiting>();
  private readonly listeners = new Set<(event: ServiceEvent) => void>();
  private buffered = '';
  private reason: Error | undefined;

  private readonly socket: Socket;

  constructor(socket: Socket) {
    this.socket = socket;
    socket.setEncoding('utf8');
    socket.on('data', (chunk: string) => this.receive(chunk));
    socket.on('error', (problem) => this.finish(new ConnectionClosed(`the connection failed: ${problem.message}`)));
    socket.on('close', () => this.finish(new ConnectionClosed('the service closed the connection')));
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
    const line = JSON.stringify(message);
    if (Buffer.byteLength(line) > MAX_MESSAGE_BYTES) {
      return Promise.reject(new RangeError(`the request is larger than ${MAX_MESSAGE_BYTES} bytes`));
    }
    return new Promise((resolve, reject) => {
      this.waiting.set(id, { resolve, reject });
      this.socket.write(`${line}\n`, (problem) => {
        if (problem) {
          this.waiting.delete(id);
          reject(new ConnectionClosed(`could not write: ${problem.message}`));
        }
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
    return new Promise((resolve) => this.socket.end(resolve));
  }

  private receive(chunk: string): void {
    this.buffered += chunk;
    let end = this.buffered.indexOf('\n');
    while (end >= 0) {
      const line = this.buffered.slice(0, end);
      this.buffered = this.buffered.slice(end + 1);
      if (line.trim()) {
        this.dispatch(line);
      }
      end = this.buffered.indexOf('\n');
    }
  }

  private dispatch(line: string): void {
    let message: { id?: number; method?: string; params?: Record<string, unknown>; result?: unknown; error?: object };
    try {
      message = JSON.parse(line);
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
