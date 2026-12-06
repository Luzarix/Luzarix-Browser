# A-03 — Native input, text and IME

| | |
|---|---|
| Question | Can the engine put input into an offscreen page so that the page cannot tell it from a person's — trusted events, complete pointer and mouse sequences, click counts, wheel deltas, keys by the profile's layout, IME composition and committed text in any language — with ≤ 4 ms (p95) from the call to the page's handler? |
| Method | Local engine build (Chromium 158.0.8127.107), offscreen mode (A-01). `luzarix::input` (`engine/src/luzarix/browser/input/`) puts events into the page window's host as platform input does; the development driver runs 25 input steps on a page served from memory that logs every event with the time its handler ran (`performance.timeOrigin + performance.now()`); the driver records the hand-over time of each step (`injected.json`). `engine/build/input_check.py`, three runs. No CDP, no OS input: the owner's mouse and keyboard are untouched. |
| Date | 2026-12-06 |
| Verdict | **go**. Every Done-when holds; p95 1.8–1.9 ms. |

## How input enters

| Kind | Path | What the page sees |
|---|---|---|
| Mouse (move, press, release, buttons left / middle / right, click count) | `ui::MouseEvent` into the window host's event sink (`WindowTreeHost::GetEventSink()`), CSS point → host pixels | `pointerover` → `mouseover` → `pointermove` → `mousemove` → `pointerdown` → `mousedown` → `pointerup` → `mouseup` → `click`; `detail` 1 and 2, `dblclick`, `auxclick` (middle), `contextmenu` (right) — and the browser's own context menu opens |
| Wheel | `ui::MouseWheelEvent` into the event sink (platform sign: a notch towards the user is −120) | `wheel` with `deltaY` +120, `deltaMode` 0; the element scrolls (240 px for two notches) |
| Keys | the window's input method (`InputMethod::DispatchKeyEvent`): key down, the platform's character event (WM_CHAR) when the key types one and no Ctrl/Alt is held, key up; the active window gets them (an open menu or popup before the page) | `keydown` / `keypress` / `beforeinput` / `input` / `keyup` with `code` from the physical key, `key` from the profile's layout: `KeyG` on ru-RU → `п` (`keyCode` 1087 on `keypress`), Shift+`KeyH` on en-US → `H`; Escape with the context menu open closes the menu and never reaches the page |
| IME | the focused text input client: `SetCompositionText` while typing, `InsertText` to commit | `compositionstart` → `compositionupdate` (`ni`, `nihao`) → `input` (`insertCompositionText`) → `compositionend` (`你好`); Russian commit `здравствуйте` the same way |

Keys and characters come from `MapKey` (`input/key_mapping.*`): the DOM code gives the Windows virtual key and the
US meaning, the core's layout tables (`core/keyboard/`) give the profile's key and character — whatever layout the
host has.

## Results (three runs)

| Done-when | Result |
|---|---|
| `isTrusted = true` | all 110 events of every run, except two `compositionend` — Chrome's own behaviour: Blink queues `compositionend` through `ScopedEventQueue`, which dispatches it untrusted, on the same path a real IME takes (`InputMethodController::DispatchCompositionEndEvent`); kept as is, it equals real Chrome |
| Full pointer / mouse sequences, `detail` | as in the table; `detail` 1, then 2 with `dblclick` |
| Wheel deltas | `deltaY` 120 per notch, `deltaMode` 0, scrolling happens |
| `KeyboardEvent.code/key` by layout (en-US, ru-RU) | text typed: `Hi привет 你好здравствуйте⏎` — `Hi ` on en-US, `привет ` on ru-RU from the same physical keys a Russian typist presses |
| IME committed text, Russian and Chinese | `你好` after composing `ni`, `nihao`; `здравствуйте` after `zdr` |
| API-to-page latency p95 ≤ 4 ms | hand-over → first handler of the step: **p50 0.34–0.40 ms, p95 1.76–1.89 ms**; max 23.7–24.0 ms is the first wheel event of a scroll (the renderer's first scroll hit test) |
| No desktop side effects | 0 engine windows on screen; nothing sent to the OS input queue |

## Findings for the production work unit (B4-06)

1. The schedule (`input.schedule`, plan §8 "precise time") runs in the browser process on the UI thread like the
   driver does; hand-over is sub-millisecond, so the schedule's own timer precision (`kPrecise` delayed tasks, as
   the frame clock of A-01) decides the timing quality.
2. Keys must follow the active window (menus, `<select>`, dialogs) — done here by the newest shown host; production
   tracks activation per offscreen host (one per profile window).
3. Not covered by this spike, all on the same paths: touch and pen (`ui::TouchEvent` / pointer details), drag and
   drop (including files), the profile clipboard, auto-repeat (`repeat` with platform intervals), coalesced events
   and `movementX/Y` on long moves, shortcuts by the profile OS (Cmd vs Ctrl), wheel phases of a trackpad.
4. `MapKey` covers the writing keys of the core's tables (en-US, ru-RU); other layouts are table files.

## Files

- Engine: `engine/src/luzarix/browser/input/` (`key_mapping`, `native_input`), dev driver steps `click`, `mouse`,
  `wheel`, `key`, `compose`, `commit` (`dev/input_steps.*`) with hand-over marks.
- Check: `engine/build/input_check.py`.
