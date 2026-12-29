# 0005 — No QUIC through the gateway until a transparent mode exists

- Status: superseded by [0006](0006-transparent-network-mode.md) (HTTP/3 has to work as in a real Chrome)
- Date: 2026-12-06

## Context

A profile whose route carries UDP was to use QUIC / HTTP/3. [Tests](../reports/network.md) showed that Chrome's QUIC session pool works only on direct connections (or QUIC proxies): with a SOCKS5 proxy configured — and the engine
reaches the internet only through the gateway's SOCKS5 listener — every request goes over TCP, whatever UDP the
route carries. WebRTC is different: its sockets are the network process's own and go through the gateway's UDP
relay (the `srflx` candidate is the way out's address).

## Decision

- QUIC stays off through the gateway. A profile behaves like Chrome behind a SOCKS5 proxy: HTTP/1.1 and HTTP/2 over
  TCP; WebRTC uses UDP through the relay when the route carries it (`proxy_udp`), otherwise `tcp_only`.
- HTTP/3 through a UDP-capable route needs a *transparent* mode, recorded here for later: no proxy
  configuration in the engine, every TCP socket of the network process connected to the gateway with SOCKS5 CONNECT
  to the destination address, every UDP socket through UDP ASSOCIATE, names resolved by `RESOLVE`. Chrome then
  believes it connects directly and uses QUIC where a site offers it.

## Consequences

- QUIC waits for the transparent mode; until then `docs/reference/network.md` says it is off through the gateway.
- Sites see no HTTP/3 from these profiles, as from any Chrome behind a SOCKS5 proxy; whether that matters for a
  target is measured with the transparent mode.
