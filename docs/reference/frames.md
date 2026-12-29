# Frame delivery

How an embedding application on the same computer gets the pictures of a page's window (`frames.open`,
[`api.md`](api.md)). Frames come from the window's compositor and are produced only when the picture changes. Every
delivery has its own ring, frame rate and size limit, and ends with `frames.close` or with the connection that opened
it: with no delivery, capture costs nothing.

What a user sees over a page is in its frames too, as far as it lies over the page: the page's own popup (the list of a
`<select>`, a date or colour picker), the browser's windows - the context menu with its submenus, suggestions of
autofill and passwords, bubbles of the toolbar (a permission, a password to save) and the popup of an extension -, and
the panels of the browser's own window: the find bar, a script's dialog, the question for a name and a password. Input
at a point of one of them reaches it, not the page under it (see "Windows over a page" in [`control.md`](control.md)).
Windows the pointer goes through - a link's address in the corner, the notice of fullscreen - are not drawn.

Two kinds of delivery share one header layout:

- **Ring** — frames in shared memory (BGRA), readable from any language;
- **Texture** — frames in shared GPU textures (D3D11 on Windows), zero copy.

A third, the **video stream** (`stream.start`, below), is H.264 the service encodes from a ring.

The layout is the frame ring **`lfr/1`** of Luzarix Emulator with every offset unchanged, so one reader reads the
frames of both products. Texture frames are those of the emulator's `lfr` 1.1 (ADR [0001](../development/adr/0001-texture-frames-lfr-1-1.md));
the browser also gives meaning to header bytes that both leave reserved (frame metadata) and writes `minor = 1`. An
`lfr/1` reader that does not know these members simply ignores them. Byte offsets in Rust:
`lb-formats/src/ring_layout.rs` (a test keeps them equal to the tables below); writer and reader: `lb-frames`.

## Names

| Object | Name (Windows, session namespace) |
|---|---|
| Ring | the `name` returned by `frames.open` (`Local\luzarix-browser-frames-<id>`, a file mapping) |
| Event of consumer `k` | `<ring name>-c<k>` (auto-reset event, created by the consumer) |
| Texture `i` (texture frames) | `<ring name>-t<i>` (D3D11 texture, named shared NT handle) |
| Fence (texture frames) | `<ring name>-f` (shared `ID3D11Fence`) |

Objects get the default security of the creating process: only the user (and the system) can open them. macOS
(later): a POSIX shared memory object of the same name without `Local\`; same layout.

## Header (offset 0, 4096 bytes) — as `lfr` 1.1

All integers little-endian, naturally aligned; "atomic" members are read and written with atomic operations.

| Offset | Size | Member | Meaning |
|---|---|---|---|
| 0 | 4 | `magic` | `LFR1` |
| 4 | 2 | `major` | 1 |
| 6 | 2 | `minor` | 1 (browser) |
| 8 | 4 | `header_size` | 4096 |
| 12 | 4 | `slot_count` | 2–4 (writers use 3) |
| 16 | 8 | `slot_size` | Bytes of one slot (multiple of 4096) |
| 24 | 8 | `slot_offset` | Offset of slot 0 (= `header_size`) |
| 32 | 4 | `writer_pid` | Writer process |
| 36 | 4 | `state` | atomic: 1 open, 2 closed (reopen by name) |
| 40 | 8 | `published` | atomic: frames published so far |
| 48 | 4 | `latest` | atomic: slot of the newest complete frame |
| 52 | 4 | `features` | atomic, `lfr` 1.1: bit 0 = the writer publishes texture frames |
| 56 | 8 | — | reserved, 0 |
| 64 | 64 | `consumers` | 8 × u64 atomic: consumer pid in the low 32 bits, bit 32 = texture consumer (1.1), 0 = free |
| 128 | 256 | `slots` | 4 slot entries of 64 bytes (below) |
| 384 | 64 | `textures` | `lfr` 1.1, valid with `features` bit 0: `adapter_luid` (u64), `dxgi_format` (u32 at 8), `texture_count` (u32 at 12), `width`, `height` (u32 at 16, 20), rest reserved |
| 448 | 64 | — | reserved, 0 |
| 512 | 1024 | `meta` | **browser**: 4 frame metadata entries of 256 bytes, entry `i` for slot `i` |
| 1536 | 2560 | — | reserved, 0 |

Slot entry (64 bytes) — as `lfr` 1.1:

| Offset | Size | Member | Meaning |
|---|---|---|---|
| 0 | 8 | `seq` | atomic: odd while the writer fills the slot, even when complete |
| 8 | 8 | `frame` | Frame number (`published` after this frame) |
| 16 | 8 | `time_us` | Capture time, host monotonic clock in µs (Windows: `QueryPerformanceCounter`) |
| 24 | 4 | `width` | Pixels |
| 28 | 4 | `height` | Pixels |
| 32 | 4 | `stride` | Bytes per row; 0 = the slot carries no pixels, only a texture (1.1) |
| 36 | 4 | `format` | DRM fourcc; browser frames are `XR24` (bytes B, G, R, X) |
| 40 | 4 | `texture` | 1.1: 1 + the shared texture holding the frame, 0 = none |
| 44 | 4 | — | reserved, 0 |
| 48 | 8 | `fence_value` | 1.1: the frame is complete in its texture once the ring's fence reaches this value |
| 56 | 8 | — | reserved, 0 |

Frame metadata entry (256 bytes, browser):

| Offset | Size | Member | Meaning |
|---|---|---|---|
| 0 | 8 | `frame` | Equals the slot's `frame` when this entry belongs to that frame |
| 8 | 4 | `dpr_milli` | Device pixel ratio × 1000 |
| 12 | 4 | `damage_count` | Damage rectangles that follow (0–8); 0 = the whole frame changed |
| 16 | 16 | `content` | Rectangle of the page's viewport inside the frame: x, y, width, height (u32, frame pixels) |
| 32 | 128 | `damage` | Up to 8 rectangles (x, y, width, height, u32) changed since the previous frame of this ring; more are merged into their bounding box |
| 160 | 96 | — | reserved, 0 |

The writer fills the metadata entry while the slot's `seq` is odd, so the slot's sequence lock covers it. The
cursor is not part of the frame: it comes as the event `page.cursor`, and an embedding application draws its own.

## Ring

Writer and reader follow `lfr/1` exactly:

- **Writer**: creates the mapping (header + `slot_count` slots), `state` = 1; for each frame picks the slot after
  `latest`, stores `seq + 1`, writes pixels, the slot entry and the metadata entry, stores `seq + 2` (release), then
  `latest` and `published + 1` (release), and sets the event of every registered consumer. On a size change it
  stores `state` = 2 and a ring of the same name follows.
- **Reader**: opens by name, checks `magic` and `major`; registers by creating its event `<ring>-c<k>` and storing
  its pid (with bit 32 for a texture consumer) into a free `consumers[k]` with a compare-exchange from 0 — the entry
  of a process that has ended may be taken over —, or polls `published`. A reader whose language has no
  compare-exchange takes entries from the last one down, its readers taking turns through a named mutex. On a wake it
  reads `latest`, reads `seq` (acquire), copies pixels and metadata, re-reads `seq` — a changed or odd value means the
  frame was being overwritten: skip it. At the end it clears its entry; `state` = 2 means reopen by name, after
  unmapping the closed ring (a larger ring of the same name cannot be created while a reader holds it).

With three slots a reader has two frame periods to copy the newest frame.

A window that shows a page in a Rust program: [`embedding-rust.md`](../guides/embedding-rust.md).

Ring readers: `lb-frames` (Rust), `luzarix_browser.FrameRing` (Python) and `luzarixbrowser.FrameRing` (Go). The
Python and Go libraries read pixel rings only, not texture frames.

## Texture (`lfr` 1.1)

With `kind: texture` the frame stays on the GPU, exactly as in the emulator's `lfr` 1.1. The writer creates
`texture_count` D3D11 textures (B8G8R8A8, the frame's size) shared with named NT handles `<ring>-t<i>` and one shared
`ID3D11Fence` `<ring>-f`, all on the adapter `adapter_luid`, and sets `features` bit 0. Per frame it renders or copies
into the texture after the newest one, signals the fence with the frame's `fence_value` and fills the slot entry
(`texture`, `fence_value`) under the slot's sequence lock as above.

- The writer reads pixels back into the slot only while a consumer without bit 32 is registered; otherwise the slot
  holds no pixels (`stride` = 0).
- A texture consumer opens the textures and the fence by name on the adapter `adapter_luid`, queues a GPU wait for
  `fence_value` and copies the texture into its own at once (the writer reuses it after two more frames).
- The engine's browser process creates the textures and the fence (ADR [0003](../development/adr/0003-texture-creator.md)); the
  fence is opened by name with `D3DKMTOpenSyncObjectNtHandleFromName` (`lb_encoder::textures`). No handle is
  duplicated into consumers.

## Video stream

`stream.start` turns a page's frames into H.264 for clients that cannot read shared memory — a web page with
WebCodecs, a client on another computer later. The service opens a ring of the page (`frames.open`, with the
stream's `fps` and `max_size`, so the engine scales on the GPU), reads it at the stream's frame rate at most and
encodes each new frame with the host's encoder (`lb-encoder`): Media Foundation on Windows — a hardware encoder
(NVENC, AMF, Quick Sync) when there is one, else the software one (`LB_H264_ENCODER=software` forces it). H.264 Main
profile, constant bit rate (0.1 bit per pixel and frame, 0.5–20 Mbit/s), low latency, a key frame every 4 seconds
and whenever a viewer joins. A still page sends nothing; a stream without viewers reads and encodes nothing.
HEVC and AV1 are refused for now (`unsupported`).

**WebSocket** (`to: websocket`): `url` of the result is `ws://127.0.0.1:<port>/streams/<stream>?token=<token>`, on
the loopback only; a wrong path or token is refused with 403. Several viewers may watch one stream. Messages:

- **Text, `config`** — before the first frame, again on every size change, and first to each new viewer:
  `{"type": "config", "codec": "avc1.4d4028", "width": 1920, "height": 1080, "fps": 30, "encoder": "…",
  "hardware": true}`. `codec`, `width` and `height` go to `VideoDecoder.configure({codec, codedWidth,
  codedHeight})` without a `description`: the units are Annex-B.
- **Binary, one access unit** — a 16-byte header, then the Annex-B bytes (parameter sets before every key frame):

| Offset | Size | Member | Meaning |
|---|---|---|---|
| 0 | 1 | `version` | 1 |
| 1 | 1 | `flags` | bit 0: key frame (`EncodedVideoChunk` `type: "key"`) |
| 2 | 2 | — | reserved, 0 |
| 4 | 4 | `index` | Units of the stream before this one (a gap: the viewer fell behind and missed units) |
| 8 | 8 | `time_us` | Presentation time, µs from the stream's first frame (`EncodedVideoChunk` `timestamp`) |
| 16 | … | — | Annex-B access unit |

A viewer that falls behind loses units and gets the next key frame. **File** (`to: {file: path}`): the Annex-B
elementary stream (`.h264`), playable by common players.

## Versions

`minor` grows when reserved bytes get a meaning (readers ignore what they do not know); anything else is a new
`major` and an ADR. `lfr/1` minor 0 readers read browser pixel rings unchanged; the browser's metadata is told
apart from other uses of those bytes by its `frame`, equal to the slot's.
