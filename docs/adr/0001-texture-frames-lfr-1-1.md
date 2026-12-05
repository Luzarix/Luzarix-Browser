# 0001 — Texture frames follow `lfr` 1.1 of Luzarix Emulator

- Status: accepted
- Date: 2026-12-04

## Context

The frame ring of the browser (`docs/frames.md`) is the emulator's `lfr/1` so that one reader reads the frames of
both products. The browser's first design of texture frames used bytes 1536–1575 of the header (shared handles
duplicated into the consumer's process, keyed mutexes). On the same day the emulator accepted its own texture frames
as `lfr` 1.1 (emulator ADR 0017): a `features` bit at offset 52, a texture block at 384, per-slot `texture` and
`fence_value` at slot offsets 40 and 48, textures and a fence opened by name (`<ring>-t<i>`, `<ring>-f`), and
consumer entries with bit 32 for texture consumers. The two designs touch different bytes, so pixel rings stay
readable by both, but a texture reader would have to know two schemes — against the reason the layout was shared.

## Decision

- Browser texture rings follow `lfr` 1.1 exactly: `features` bit 0, the texture block at 384, slot `texture` and
  `fence_value`, named textures and fence, consumer bit 32. The browser's frame metadata (offset 512, entries of
  256 bytes) stays; bytes 1536–1575 go back to reserved.
- Readers open textures by name, so the service no longer duplicates handles into consumers. Which process creates
  the textures and the fence — the engine's GPU process, or the service on the engine's adapter with the handles
  duplicated into the engine — is settled by spike WU-A-02 (named objects from the sandboxed GPU process may be
  refused); readers do not see the difference.
- `minor` stays 1: the browser's metadata and `lfr` 1.1 textures use different reserved bytes, and a reader tells
  them apart by `features` (textures) and by a metadata `frame` equal to the slot's (metadata).

## Consequences

- One texture reader (the emulator's reference reader, `luz-platform` `media::textures`) reads browser texture rings.
- `frames.open` drops `consumer_pid` (it only named the process to duplicate handles into): `kind: texture` returns
  the ring name, and the texture and fence names follow from it.
- `lb-frames` gets no handle-duplication module; WU-B4-03 covers the `lfr` 1.1 fields and texture-consumer
  registration, WU-B4-04 the textures themselves.
