# 0007 — Device model delivery: per browser context, over Mojo, into Chromium's own mechanisms

- Status: accepted
- Date: 2026-12-07

## Context

Every surface is computed from the profile's device model and from nothing else. The value must be in
place before a page's first script, in every frame and worker, and in the network stack's headers; command-line
values are visible to other programs and are not allowed. A host may later run several profiles (`pooled`,
ADR 0004), so delivery is per browser context, never process-wide in the browser process. The [open patches
studied](../reports/patch-inventory.md) deliver one model per browser process (Fury) or as command-line switches
(Clearcote, fingerprint-chromium).

## Decision

- **Browser process**: the model is kept per `BrowserContext` (`//luzarix/browser/model`). It arrives with `lbc/1`
  `contexts.open` (`model`); until the engine speaks `lbc/1`, development builds read it once from
  `LUZARIX_DEVICE_MODEL` (the same JSON) at `ChromeBrowserMainParts::PreCreateThreads` and remove the variable. A
  malformed model ends the browser.
- **Renderer processes**: a renderer process serves one browser context. At `RenderProcessWillLaunch` the browser
  sends the context's model over the channel-associated `luzarix.mojom.RendererModel` — the pattern of Chrome's own
  `RendererConfiguration` — so it travels on the IPC channel ahead of every request to create a frame or a worker.
  The renderer keeps it process-wide for every thread (`//luzarix/renderer/fingerprint`).
- **Chromium's own mechanisms carry values wherever they exist**, so frames, workers and the network agree by
  construction: the user agent and its metadata reach `InitializeRenderer`, shared and service worker start
  parameters, navigation headers, `ClientHints` and `NetworkContextParams.user_agent` through one content-level hook
  (`//luzarix/browser/hooks`, asked with the context, Chrome's value as fallback); the time zone becomes the
  renderer's host time zone in `TimeZoneController` (ICU default, every isolate and worker told; DevTools overrides
  still work on top). Where Chromium has no mechanism, the C++ reading point asks `//luzarix/renderer/fingerprint`
  (hardware concurrency, WebGL strings, canvas readback).
- **Layering**: Blink depends on `//luzarix/renderer/fingerprint` (base, skia and the core only — never content);
  content depends on `//luzarix/browser/hooks` (no content dependency). A surface named in
  `diagnostics.disabled_surfaces` returns Chrome's own value at its hook.

## Consequences

- Values are in place in the first script of the first page and in every context ([report](../reports/surfaces.md)); no
  JavaScript-visible trace, because no JavaScript is involved.
- The mojom `DeviceModel` grows with each surface; the browser-side table per context is filled by `lbc/1`
  `contexts.open` (until that works, every context of a host shares the host's model, which is right for `isolated`).
  `pooled` needs nothing more for these surfaces.
- In development builds the model sits in the browser process's environment until it starts; child processes
  started before `PreCreateThreads` (the crash handler) inherit it. `lbc/1` removes this path.
