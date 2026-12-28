// Errors of the client: one `kind` per error of lba/1 (docs/reference/api.md "Errors"). Branch on `error.kind` or use
// the helpers (`isKind(error, 'not_found')`), never on the message.

export type ErrorKind =
  | 'parse_error' | 'invalid_request' | 'method_not_found' | 'invalid_params' | 'internal_error'
  | 'invalid_state' | 'not_supported' | 'busy' | 'not_found' | 'engine_unavailable' | 'timeout' | 'resource'
  | 'incompatible' | 'conflict' | 'force_required' | 'proxy_failed' | 'validation_failed' | 'transfer_rejected'
  | 'navigation_failed' | 'not_actionable' | 'unauthorized';

/** The service answered with an error object: `{code, message, data: {kind, retryable, detail?}}`. */
export class ApiError extends Error {
  readonly code: number;
  readonly kind: ErrorKind | string;
  readonly retryable: boolean;
  readonly detail: string | undefined;

  constructor(code: number, message: string, kind: string, retryable: boolean, detail?: string) {
    super(`${kind}: ${message}${detail ? ` (${detail})` : ''}`);
    this.name = 'ApiError';
    this.code = code;
    this.kind = kind;
    this.retryable = retryable;
    this.detail = detail;
  }
}

/** The connection to the service ended; calls still waiting fail with this. */
export class ConnectionClosed extends Error {
  constructor(message = 'the connection is closed') {
    super(message);
    this.name = 'ConnectionClosed';
  }
}

/** No service answers at the endpoint and none could be started. */
export class ServiceUnavailable extends Error {
  constructor(message: string) {
    super(message);
    this.name = 'ServiceUnavailable';
  }
}

export function isKind(error: unknown, kind: ErrorKind): boolean {
  return error instanceof ApiError && error.kind === kind;
}

interface RawError {
  code?: number;
  message?: string;
  data?: { kind?: string; retryable?: boolean; detail?: string };
}

/** The exception for an `error` member of a response. */
export function fromErrorObject(error: RawError): ApiError {
  return new ApiError(error.code ?? -32603, error.message ?? '', error.data?.kind ?? 'internal_error',
    error.data?.retryable ?? false, error.data?.detail);
}
