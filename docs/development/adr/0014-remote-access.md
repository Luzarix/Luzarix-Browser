# 0014 — The API over the network: a WebSocket, a token, a pinned certificate

- Status: accepted
- Date: 2026-12-23

## Context

`lba/1` runs over an endpoint of the user (named pipe, Unix socket) that no other user and no web page can reach. Web
pages and programs on other computers need another way in. The service drives browsers with the user's sessions, so
that way in must not be open by accident, and must not be usable by a page the user happens to visit, by another
computer that can reach the port, or by somebody who listens to the network.

## Decision

- **A WebSocket listener inside `lb-server`**, one JSON message per text frame, the same connections, calls and events
  behind it. Off until the user turns it on (`remote_access` in the settings); `127.0.0.1` and a free port by default.
- **A token of 256 random bits**, made by the service, kept in its protected secrets, passed in `session.hello` — not in
  the URL, where it would get into logs and histories. The server keeps its SHA-256 only and compares in constant time.
  It is shown and replaced by `service.remote_access.token` / `replace_token`, which a network client cannot call;
  replacing it disconnects the clients that used the old one.
- **Beyond loopback only TLS.** The certificate is self-signed, made once per installation; clients pin its SHA-256
  fingerprint, which the user reads in the settings. An authority cannot vouch for an address of a home network, and the
  name in the certificate (`localhost`) tells a scanner nothing. Without TLS the listener does not open there.
- **Web pages are refused unless the user listed their origin**, and a request whose `Host` is a name that is not this
  computer's is refused too: a page cannot get in by pointing its own name at `127.0.0.1` (DNS rebinding).
- **Limits** for connections that have not shown the token: 10 s, 8 per address, 32 in all; 10 wrong tokens of one
  address silence it for 10 minutes. Refused pages are not counted, or a hostile page could lock the user out. 64
  clients, 64 calls of one client at once, 4 MiB per message; a client that takes nothing of what it is sent for 20 s is
  disconnected.
- **What only a program on the computer can do is refused** with `not_supported` and the detail `local_only`: paths of
  the local disk, `file:` and other addresses that are not of the web, CDP (it opens those), shared-memory frames, the
  token, the shutdown, the settings of remote access itself. The rules are one table (`lb-api/src/local_only.rs`); a
  test compares it with the schema, so that a method with a new path parameter cannot be forgotten. They look at the
  parsed params, not at the text.

## Consequences

- A stolen token is worth the user's browsers, not the user's files. It does not open the door wider or outlive a
  replacement.
- A service that listens to the network does not end after the quiet period: its clients could not start it again.
- A browser asks its user to accept the certificate once (it cannot pin one); Node and other programs pin it.
- Video streams and CDP endpoints stay on `127.0.0.1`: `stream.start` works for network clients on the same computer,
  others get `local_only` until streams go through this listener.
- TLS is rustls with aws-lc (`aws-lc-rs`), for the listener and for the test servers alike. rustls deprecates its other
  provider, `ring`, for having no post-quantum key exchange; with aws-lc a client that knows X25519MLKEM768 uses it, so
  traffic recorded today stays closed to a later quantum computer. The price is size: the release `lbd` grew from 20.14
  to 21.02 MB. It needs no tool beyond the C compiler (without NASM it links the assembler objects its crate carries)
  and comes under ISC, Apache-2.0, MIT and BSD-3-Clause.
- On macOS there is no TLS yet: the C code of aws-lc is left out of that target, whose checks run on Windows without a
  compiler for it. The listener therefore opens on loopback only there, until the macOS stage builds on macOS itself.
