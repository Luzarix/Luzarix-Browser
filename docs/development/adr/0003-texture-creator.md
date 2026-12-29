# 0003 — The engine's browser process creates the shared textures of a frame ring

- Status: accepted
- Date: 2026-12-06

## Context

ADR 0001 made browser texture frames follow `lfr` 1.1 (named textures `<ring>-t<i>`, a named shared fence
`<ring>-f`, no handle duplication into consumers) and left open which process creates them: the engine's
GPU process (sandboxed: named objects may be refused) or the service on the engine's adapter (handles duplicated
into the engine). [Measurements](../reports/frames.md) showed a third option: the engine's browser process, which receives every captured
frame anyway.

## Decision

- The engine's browser process creates a D3D11.4 device on the adapter of the frames, the textures (B8G8R8A8,
  `D3D11_RESOURCE_MISC_SHARED | SHARED_NTHANDLE`) and the shared fence, names them as `lfr` 1.1 says, fills the
  texture block of the ring and signals the fence per frame.
- Readers open the textures with `OpenSharedResourceByName` and the fence through
  `D3DKMTOpenSyncObjectNtHandleFromName` (`lb_encoder::textures`), exactly as for the emulator's rings.
- The service creates no GPU objects for frames.

## Consequences

- No handle passes between processes; the GPU process sandbox stays as it is.
- Frames reach the textures today by an upload from viz's readback (95 of 100 within 11.2 ms); a GPU-to-GPU copy from viz's
  shared images into the same named textures changes nothing for readers.
- Several profiles of a pooled host share the browser process's device; each ring has its own textures and fence.
