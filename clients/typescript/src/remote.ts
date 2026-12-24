// The network endpoint from Node: a WebSocket over TCP or TLS. The service's certificate is its own, so a client
// pins its fingerprint; it is compared before a byte of the session is sent.

import { createHash, randomBytes } from 'node:crypto';
import { connect as connectPlain, type Socket } from 'node:net';
import { connect as connectTls, type TLSSocket } from 'node:tls';

import { ServiceUnavailable } from './errors.ts';
import { CLOSE, FrameReader, PING, PONG, TEXT, encodeFrame } from './frames.ts';
import { closeReason, remoteUrl, type Receiver, type Transport } from './transport.ts';

/** How long the connection and its handshakes may take. */
const OPEN_MS = 15_000;
/** The service sends something at least every 30 s; after this long without a byte it is gone. */
const SILENCE_MS = 90_000;
const LONGEST_HEAD = 16 << 10;
const WEB_SOCKET_ID = '258EAFA5-E914-47DA-95CA-C5AB0DC85B11';

/** Opens the WebSocket of the service. `fingerprint`: SHA-256 of its certificate; without it an authority the system
 * trusts must have signed the certificate (a proxy of your own in front of the service). */
export async function openRemote(address: string, fingerprint?: string): Promise<Transport> {
  const url = remoteUrl(address);
  const pin = fingerprint === undefined ? undefined : normalized(fingerprint);
  if (pin && url.protocol === 'ws:') {
    throw new TypeError('ws:// has no certificate to compare with a fingerprint: use wss://');
  }
  const socket = dial(url, pin);
  socket.setNoDelay(true);
  try {
    return new RemoteTransport(socket, await inTime(socket, upgrade(socket, url, pin)));
  } catch (problem) {
    socket.destroy();
    const reason = problem instanceof Error ? problem.message : String(problem);
    throw new ServiceUnavailable(`no connection to the service at ${url.host}: ${reason}`);
  }
}

function normalized(fingerprint: string): string {
  const digits = fingerprint.replace(/[:\s]/g, '').toUpperCase();
  if (!/^[0-9A-F]{64}$/.test(digits)) {
    throw new TypeError('a fingerprint is the SHA-256 of the certificate: 64 hexadecimal digits');
  }
  return digits;
}

function dial(url: URL, pin: string | undefined): Socket {
  const host = url.hostname.replace(/^\[|\]$/g, '');
  if (url.protocol === 'ws:') {
    return connectPlain({ host, port: Number(url.port || 80) });
  }
  const isName = !/^[\d.]+$|:/.test(host);
  // With a pin the certificate is compared in `trusted`; its signer means nothing then.
  return connectTls({
    host, port: Number(url.port || 443), servername: isName ? host : '', rejectUnauthorized: pin === undefined,
  });
}

function inTime<T>(socket: Socket, opening: Promise<T>): Promise<T> {
  let timer: NodeJS.Timeout | undefined;
  const ended = new Promise<never>((_, reject) => {
    timer = setTimeout(() => reject(new Error(`no answer in ${OPEN_MS / 1000} s`)), OPEN_MS);
    socket.once('error', reject);
    socket.once('close', () => reject(new Error('the connection was closed')));
  });
  return Promise.race([opening, ended]).finally(() => clearTimeout(timer));
}

/** Throws unless the service has shown the pinned certificate. */
function trusted(socket: TLSSocket, pin: string): void {
  const certificate = socket.getPeerX509Certificate();
  const shown = certificate && createHash('sha256').update(certificate.raw).digest('hex').toUpperCase();
  if (shown !== pin) {
    throw new Error('its certificate has another fingerprint: this is not the service you know, or it was set up '
      + 'again (compare with the fingerprint in its settings)');
  }
}

/** The handshakes; the bytes that came after them. */
async function upgrade(socket: Socket, url: URL, pin: string | undefined): Promise<Buffer> {
  await new Promise<void>((done) => socket.once(url.protocol === 'wss:' ? 'secureConnect' : 'connect', done));
  if (pin) {
    trusted(socket as TLSSocket, pin);
  }
  const key = randomBytes(16).toString('base64');
  const lines = [
    `GET ${url.pathname} HTTP/1.1`, `Host: ${url.host}`, 'Upgrade: websocket', 'Connection: Upgrade',
    `Sec-WebSocket-Key: ${key}`, 'Sec-WebSocket-Version: 13', '', '',
  ];
  socket.write(lines.join('\r\n'));
  const { head, rest } = await readHead(socket);
  const status = /^HTTP\/1\.1 (\d{3})/.exec(head)?.[1];
  if (status !== '101') {
    throw new Error(status ? `it refused the connection (HTTP ${status})` : 'it does not speak WebSocket');
  }
  const accept = createHash('sha1').update(key + WEB_SOCKET_ID).digest('base64');
  if (/^sec-websocket-accept:\s*(\S+)\s*$/im.exec(head)?.[1] !== accept) {
    throw new Error('it does not speak WebSocket');
  }
  return rest;
}

function readHead(socket: Socket): Promise<{ head: string; rest: Buffer }> {
  return new Promise((resolve, reject) => {
    let read = Buffer.alloc(0);
    const take = (chunk: Buffer) => {
      read = Buffer.concat([read, chunk]);
      const end = read.indexOf('\r\n\r\n');
      if (end >= 0) {
        socket.off('data', take);
        socket.pause();
        resolve({ head: read.subarray(0, end).toString('latin1'), rest: read.subarray(end + 4) });
      } else if (read.length > LONGEST_HEAD) {
        reject(new Error('it does not speak WebSocket'));
      }
    };
    socket.on('data', take);
  });
}

class RemoteTransport implements Transport {
  private readonly socket: Socket;
  private readonly early: Buffer;
  private readonly frames = new FrameReader();
  private reason: string | undefined;

  constructor(socket: Socket, early: Buffer) {
    this.socket = socket;
    this.early = early;
    socket.on('error', (problem) => { this.reason ??= `the connection failed: ${problem.message}`; });
    socket.setTimeout(SILENCE_MS, () => {
      this.reason ??= 'the service does not answer any more';
      socket.destroy();
    });
  }

  listen(receiver: Receiver): void {
    const closed = () => receiver.closed(this.reason ?? closeReason(undefined, ''));
    if (this.socket.destroyed) {
      closed();
      return;
    }
    this.socket.on('close', closed);
    this.receive(this.early, receiver);
    this.socket.on('data', (chunk: Buffer) => this.receive(chunk, receiver));
    this.socket.resume();
  }

  send(message: string): Promise<void> {
    return this.write(TEXT, Buffer.from(message));
  }

  async close(): Promise<void> {
    if (this.socket.destroyed) {
      return;
    }
    const gone = new Promise<void>((done) => this.socket.once('close', () => done()));
    await this.write(CLOSE, Buffer.from([0x03, 0xe8])).catch(() => {});
    this.socket.end();
    const timer = setTimeout(() => this.socket.destroy(), 1_000);
    await gone;
    clearTimeout(timer);
  }

  private write(opcode: number, payload: Uint8Array): Promise<void> {
    return new Promise((resolve, reject) => {
      this.socket.write(encodeFrame(opcode, payload), (problem) => (problem ? reject(problem) : resolve()));
    });
  }

  private receive(chunk: Buffer, receiver: Receiver): void {
    try {
      for (const { opcode, payload } of this.frames.push(chunk)) {
        if (opcode === TEXT) {
          receiver.message(payload.toString('utf8'));
        } else if (opcode === PING) {
          this.write(PONG, payload).catch(() => {});
        } else if (opcode === CLOSE) {
          const code = payload.length >= 2 ? payload.readUInt16BE(0) : undefined;
          this.reason ??= closeReason(code, payload.subarray(2).toString('utf8'));
          this.write(CLOSE, payload.subarray(0, 2)).catch(() => {});
          this.socket.end();
        }
      }
    } catch (problem) {
      this.reason ??= `the connection failed: ${(problem as Error).message}`;
      this.socket.destroy();
    }
  }
}
