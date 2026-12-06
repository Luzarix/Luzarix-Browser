# A-02 — Frame export: ring and D3D11 shared textures

| | |
|---|---|
| Question | Can the engine deliver the pictures of an offscreen page to a reader on the same computer through the frame ring (`lfr/1`, CPU) and through shared D3D11 textures (`lfr` 1.1), within the targets of plan §3 (≤ 25 ms ring, ≤ 16 ms texture), only when the picture changes, and at no cost without consumers? Which process creates the textures and the fence (ADR 0001 left it open)? |
| Method | Local engine build (Chromium 158.0.8127.107) in offscreen mode (A-01) on a page whose box moves every animation frame for 7 s and then stands still; the development driver starts page capture into a ring (`{"frames": <ring>, "textures": …}`); the service-side readers run as separate processes: `lb-frames` example `ring_probe` (pixel consumer) and `lb-encoder` example `texture_probe` (texture consumer). `engine/build/frame_ring_check.py [--textures]`. Owner's PC: i5-9400F, GTX 1660, 144 Hz monitor; model refresh rate 60 Hz; page 1264×705 at DPR 1. |
| Date | 2026-12-06 |
| Verdict | **go**. Both outputs reach a reader within the targets; frames only on change; capture exists only while asked for. Textures are created by the engine's browser process (ADR [0003](../adr/0003-texture-creator.md)). |

## How a frame travels

1. viz's `FrameSinkVideoCapturer` on the page's view (`RenderWidgetHostView::CreateVideoCapturer`, ARGB, shared
   memory, resolution = the view in device pixels, minimum period 1/fps, no auto-throttling) — the capturer copies
   the composited surface only when it changes and reports the changed rectangle (`capture.update_rect`).
2. `luzarix::capture::PageCapture` takes each frame and publishes it with the C++ ring writer of the core
   (`core/frames/ring_writer.*`, offsets checked equal to `lb-formats` by a test) into a named file mapping
   (`capture/win/named_frame_ring.*`), stamped with the frame's `capture_begin_time` on the QPC clock of `lfr/1`, the
   damage rectangle in the metadata, and wakes every registered consumer's event.
3. Texture rings (`capture/win/shared_textures.*`): the browser process holds a D3D11.4 device on the default adapter
   and three B8G8R8A8 textures shared by name (`<ring>-t<i>`) plus a shared fence (`<ring>-f`); each frame is
   uploaded into the next texture, the fence signalled, and the slot carries `texture` and `fence_value`. Pixels go
   into the ring only while a pixel consumer is registered — otherwise the slot has `stride` 0.
4. Readers: `FrameReader` (pixel copy under the sequence lock, `lb-frames`), `FrameReader::read_entry` +
   `lb_encoder::textures::SharedTextures` (textures by name, the fence by name through
   `D3DKMTOpenSyncObjectNtHandleFromName` as the emulator's reference reader does, GPU or CPU wait on the fence).

## Results

| Output | Frames | Latency capture → reader, p50 / p95 / max | Target | While the page stands still |
|---|---|---|---|---|
| Ring (`lfr/1`, pixel consumer) | 59.7 fps of a 60 Hz animation | **8.4 / 12.4 / 23.8 ms** | ≤ 25 ms | 0 frames in 3 s |
| Textures (`lfr` 1.1, texture consumer) | every frame texture-only (`stride` 0) | **9.0 / 11.2 / 19.1 ms** (fence reached, seen by the CPU) | ≤ 16 ms | 0 frames in 3 s |

The pictures read back from the ring and from the texture are the page (1264×705; the moving box at its place).
The texture probe waits on each frame's fence before it reads the next entry, so it counts fewer frames (89 in its
4 s window) than the ring probe; the engine publishes every captured frame either way.

**No cost without consumers**: capture exists only from `frames` (later `frames.open` over `lbc/1`) until the ring
closes; an idle page produces no frames even while captured (0 in 3 s above).

## Findings for the production work units

1. **Texture creator: the engine's browser process** (ADR 0003). It is not sandboxed, so named NT handles and a
   shared fence work there without asking the GPU process or duplicating handles; readers on the same adapter open
   everything by name as `lfr` 1.1 wants. The service stays out of the GPU.
2. **Zero copy is next, not needed for the targets.** Today the frame goes GPU → shared memory (viz readback) →
   upload into the shared texture: 11.2 ms p95 already meets ≤ 16 ms. B4-04 moves textures to viz's GPU path
   (`BufferFormatPreference::kPreferSharedImageWithNativeHandle`: BGRA shared images with a DXGI handle, copied on
   the GPU into the named textures after the frame's sync token) and keeps the readback only for pixel consumers.
3. **Popups are not in the page capture.** `<select>`, pickers and menus are separate cloaked windows (A-01): the
   frame carries the page only. B4-02 / B4-04: compose popup surfaces over the frame by their view bounds (the
   capture of a popup view works the same way), or parent menus inside the browser window offscreen.
4. **Size changes** recreate the ring under the same name (`state` = 2 first); a reader that holds the old mapping
   keeps the old object alive, so B4-04 waits for consumers to reopen before the new mapping is made, or uses a
   generation suffix in the name returned by `frames.open`.
5. **Clock**: `base::TimeTicks` on this PC counts QPC microseconds (high-resolution), equal to the service's
   `monotonic_us`; the writer falls back to the current QPC time otherwise.

## Files

- Engine: `engine/src/luzarix/core/frames/` (layout, writer, 6 tests), `engine/src/luzarix/browser/capture/`
  (`page_capture`, `win/named_frame_ring`, `win/shared_textures`), dev driver step `frames`.
- Service: `lb-frames` (`Frame::texture`, `Frame::fence_value`, `FrameReader::textures`, `read_entry`, example
  `ring_probe`), `lb-encoder::textures` (open textures and fence by name, wait, read back), example `texture_probe`.
- Checks: `engine/build/frame_ring_check.py [--textures]`, `engine/tests/build/test_ring_layout_mirror.py`.
