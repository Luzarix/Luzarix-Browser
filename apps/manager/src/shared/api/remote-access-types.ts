/** Access to the API over the network (`docs/reference/api.md`, "Remote access"), as the window uses it. */

/** `service.remote_access.status`: where the service listens to the network now, or why it does not. */
export interface RemoteAccessStatus {
  enabled: boolean;
  /** `fingerprint`: SHA-256 of the certificate; absent on a loopback address, which has no TLS. */
  listening?: { address: string; port: number; fingerprint?: string };
  error?: { reason: "port_in_use" | "address_missing" | "not_permitted" | "no_tls" | "other"; message: string };
  clients: number;
}
