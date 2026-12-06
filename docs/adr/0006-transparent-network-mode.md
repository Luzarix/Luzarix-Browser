# 0006 — Transparent network mode: QUIC and DNS like a real Chrome

- Status: accepted (supersedes [0005](0005-quic-through-the-gateway.md))
- Date: 2026-12-06

## Context

The owner requires HTTP/3 (QUIC) as a real Chrome uses it. Chrome's QUIC session pool works only on direct
connections: with a proxy configured — and A-05 configured the gateway as a SOCKS5 proxy — every request is TCP
(ADR 0005). A real Chrome on a direct network also resolves names with its built-in DNS client, including HTTPS
records that announce HTTP/3 before the first connection.

## Decision

- **No proxy configuration in the engine.** Chrome believes it connects directly and makes every protocol choice
  itself (HTTP/1.1, HTTP/2, HTTP/3 via Alt-Svc and HTTPS records, connection racing).
- **TCP**: the network process's socket factory gives each transport socket a SOCKS5 CONNECT through the gateway
  to the destination address (logged in with the route token). Chrome sees a connected socket to that address.
- **UDP**: every datagram socket of the network process (QUIC, WebRTC) goes through the gateway's UDP relay
  (SOCKS5 UDP ASSOCIATE, `RelayUdpSocket` of A-05); a route without UDP fails QUIC, and Chrome falls back to TCP
  as on a network that blocks UDP.
- **DNS**: Chrome's own DNS client keeps working; its name server is a DNS endpoint of the gateway on
  `127.0.0.1` (one per route). The gateway forwards each query unchanged through the route's way out (UDP through
  the route's association, or DNS over HTTPS through its TCP tunnel), so answers — A, AAAA, HTTPS records — are
  those a device behind the exit gets. The system resolver is never asked; `RESOLVE` (A-05) stays as a fallback.
- The socket policy of A-05 stays: TCP only to the gateway's endpoints, UDP binds only on 127.0.0.1.

## Consequences

- HTTP/3 works on routes that carry UDP; on others QUIC fails and Chrome uses TCP, as a real Chrome does where UDP
  is blocked.
- The gateway gets a per-route DNS endpoint; the engine gets the gateway's DNS endpoint with its context's network
  (`lbc/1` `contexts.open` → `network`).
- Plan §6.1 "host names travel inside SOCKS5" becomes "names are resolved by Chrome's DNS client through the
  gateway's DNS endpoint"; §6.3 QUIC follows the route's UDP again.
