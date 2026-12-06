# 0005 — No QUIC through the gateway until a transparent mode exists

- Status: superseded by [0006](0006-transparent-network-mode.md) (the owner requires HTTP/3 as in a real Chrome)
- Date: 2026-12-06

## Context

Plan §6.3 turns QUIC / HTTP/3 on for a profile when its route carries UDP. Spike A-05 found that Chrome's QUIC
session pool works only on direct connections (or QUIC proxies): with a SOCKS5 proxy configured — and the engine
reaches the internet only through the gateway's SOCKS5 listener — every request goes over TCP, whatever UDP the
route carries. WebRTC is different: its sockets are the network process's own and go through the gateway's UDP
relay (A-05: `srflx` candidate = the way out's address).

## Decision

- QUIC stays off through the gateway. A profile behaves like Chrome behind a SOCKS5 proxy: HTTP/1.1 and HTTP/2 over
  TCP; WebRTC uses UDP through the relay when the route carries it (`proxy_udp`), otherwise `tcp_only`.
- HTTP/3 through a UDP-capable route needs a *transparent* mode, recorded here for a later work unit: no proxy
  configuration in the engine, every TCP socket of the network process connected to the gateway with SOCKS5 CONNECT
  to the destination address, every UDP socket through UDP ASSOCIATE, names resolved by `RESOLVE`. Chrome then
  believes it connects directly and uses QUIC where a site offers it.

## Consequences

- Plan §6.3 "QUIC on when the route carries UDP" waits for the transparent mode; `docs/network.md` "QUIC and WebRTC"
  says QUIC is off through the gateway.
- Sites see no HTTP/3 from these profiles, as from any Chrome behind a SOCKS5 proxy; whether that matters for a
  target is measured with the transparent mode.
