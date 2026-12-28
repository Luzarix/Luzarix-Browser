// The local endpoint: one JSON message per line over the user's named pipe or socket (docs/reference/api.md
// "Transport").

import { connect, type Socket } from 'node:net';

import type { Receiver, Transport } from './transport.ts';

/** Opens the endpoint once; rejects when nothing listens. */
export function openLocal(address: string): Promise<Transport> {
  return new Promise((resolve, reject) => {
    const socket = connect({ path: address });
    socket.once('connect', () => {
      socket.removeAllListeners('error');
      resolve(new LocalTransport(socket));
    });
    socket.once('error', reject);
  });
}

class LocalTransport implements Transport {
  private buffered = '';
  private readonly socket: Socket;

  constructor(socket: Socket) {
    this.socket = socket;
    socket.setEncoding('utf8');
  }

  listen(receiver: Receiver): void {
    this.socket.on('data', (chunk: string) => this.receive(chunk, receiver));
    this.socket.on('error', (problem) => receiver.closed(`the connection failed: ${problem.message}`));
    this.socket.on('close', () => receiver.closed('the service closed the connection'));
  }

  send(message: string): Promise<void> {
    return new Promise((resolve, reject) => {
      this.socket.write(`${message}\n`, (problem) => (problem ? reject(problem) : resolve()));
    });
  }

  close(): Promise<void> {
    return new Promise((resolve) => this.socket.end(resolve));
  }

  private receive(chunk: string, receiver: Receiver): void {
    this.buffered += chunk;
    let end = this.buffered.indexOf('\n');
    while (end >= 0) {
      const line = this.buffered.slice(0, end);
      this.buffered = this.buffered.slice(end + 1);
      if (line.trim()) {
        receiver.message(line);
      }
      end = this.buffered.indexOf('\n');
    }
  }
}
