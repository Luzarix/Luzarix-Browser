// What a connection needs of its transport: whole messages out and in, and the reason when it ends.

/** Largest message of the API in bytes (docs/reference/api.md "Transport"). */
export const MAX_MESSAGE_BYTES = 4 << 20;

export interface Receiver {
  /** A message of the service. */
  message(text: string): void;
  /** The transport ended; nothing follows. */
  closed(reason: string): void;
}

export interface Transport {
  /** Delivers what comes to `receiver`, from now on. */
  listen(receiver: Receiver): void;
  /** Sends one message; rejects when the transport cannot take it any more. */
  send(message: string): Promise<void>;
  /** Ends the transport once what was sent has left. */
  close(): Promise<void>;
}

/** Where the service listens to the network, with the token of its settings. */
export interface RemoteAddress {
  /** `wss://192.0.2.7:9222`; `ws://` only for this computer (`ws://127.0.0.1:9222`). */
  url: string;
  /** The token (`lbctl service token`, or the manager's settings). */
  token: string;
}

/** The URL of the API, checked: beyond this computer the token never travels in the clear. */
export function remoteUrl(text: string): URL {
  const url = new URL(text);
  if (url.protocol !== 'ws:' && url.protocol !== 'wss:') {
    throw new TypeError(`the address of the service is ws:// or wss://, not ${url.protocol}//`);
  }
  if (url.username || url.password || url.search) {
    throw new TypeError('the token is an option of its own, not a part of the address');
  }
  const local = url.hostname === 'localhost' || url.hostname === '[::1]' || /^127(\.\d+){3}$/.test(url.hostname);
  if (url.protocol === 'ws:' && !local) {
    throw new TypeError(`${url.host} is another computer: use wss://`);
  }
  return url;
}

/** The reason in the words of a close frame. */
export function closeReason(code: number | undefined, reason: string): string {
  const said = reason || (code && code !== 1000 && code !== 1005 ? `code ${code}` : '');
  return `the service closed the connection${said ? `: ${said}` : ''}`;
}
