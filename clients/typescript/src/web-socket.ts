// The network endpoint from a web page: the browser's own WebSocket, one JSON message per text frame.

import { ServiceUnavailable } from './errors.ts';
import { closeReason, remoteUrl, type Receiver, type Transport } from './transport.ts';

/** Opens the WebSocket of the service. A browser tells a page nothing about why it did not open. */
export function openWebSocket(address: string): Promise<Transport> {
  const url = remoteUrl(address);
  return new Promise((resolve, reject) => {
    const socket = new WebSocket(url);
    const refused = () => reject(new ServiceUnavailable(`no connection to the service at ${url.host}: it is not `
      + 'reachable, does not allow this page (origins in its settings), or the browser does not trust its certificate'));
    socket.addEventListener('close', refused, { once: true });
    socket.addEventListener('open', () => {
      socket.removeEventListener('close', refused);
      resolve(new WebSocketTransport(socket));
    }, { once: true });
  });
}

class WebSocketTransport implements Transport {
  private readonly socket: WebSocket;

  constructor(socket: WebSocket) {
    this.socket = socket;
  }

  listen(receiver: Receiver): void {
    this.socket.addEventListener('message', (event) => {
      if (typeof event.data === 'string') {
        receiver.message(event.data);
      }
    });
    this.socket.addEventListener('close', (event) => receiver.closed(closeReason(event.code, event.reason)));
    if (this.socket.readyState > WebSocket.OPEN) {
      receiver.closed(closeReason(undefined, ''));
    }
  }

  send(message: string): Promise<void> {
    if (this.socket.readyState !== WebSocket.OPEN) {
      return Promise.reject(new Error('the connection is closed'));
    }
    this.socket.send(message);
    return Promise.resolve();
  }

  close(): Promise<void> {
    if (this.socket.readyState === WebSocket.CLOSED) {
      return Promise.resolve();
    }
    return new Promise((resolve) => {
      this.socket.addEventListener('close', () => resolve(), { once: true });
      this.socket.close();
    });
  }
}
