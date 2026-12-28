# 0022 — A visible window has the profile's screen

- Status: accepted
- Date: 2026-12-28

## Context

Offscreen, a page sees the screen of the device model. In a window on the desktop it saw the monitor of the computer,
and the manager opens every profile that way. Each profile was consistent in itself, but all profiles of a computer had
one screen, and not the one they were shown to have. The screen is one of the three values by which services tie
visits together (ADR 0018), and a profile started once by a program and once by hand had two of them.

A window on the desktop is really there: it has a place, a largest size and, in fullscreen, exactly the monitor's. A
page reads all of it. A screen that is only claimed is contradicted by the first window that is maximised on another
one, so the claim alone is not enough.

## Decision

- **The generator draws a screen that the primary monitor can be.** The same monitor is 1920×1080 at 100 %, 1536×864
  at 125 % and 1280×720 at 150 %: three screens that two of three Windows computers have, and at each of them a window
  fills the monitor. When the computers with these screens run out (ADR 0018), a smaller screen follows, for which the
  monitor has room, and then a larger one, on which a window is never maximised. Where the statistics know fewer than three screens that fill the monitor, it draws one of the
  smaller ones at once, and where there are too few of those, too (a server), any. Text does not get smaller than at
  80 % of the scale the user has. A size asked for is taken as it is.
- **The service starts a visible host with the scale of the model** (`--force-device-scale-factor`): the browser and
  its pages are drawn as on a monitor set to that scale.
- **The engine tells pages of the model's screen** and keeps the window to it (`visible_screens.h`): the size, the
  available area, the depth of colour, the number of screens. A window is never larger than the model's available area,
  maximised or dragged. The browser's own menus and dialogs go on seeing the monitor.
- Windows makes a maximised window as large as the work area when only a few pixels are missing, as at 125 %, where the
  taskbar of the model takes 60 pixels and the real one 48. There the page ends where the model's screen does and a
  strip of the background is left below it.
- A model of several screens, made after this computer (`like_host`), keeps the monitors as they are.

## Consequences

- One monitor gives three screens first and the other eighteen after them. So there are still 60 profiles without a
  twin on 4 logical processors and 100 on 6 (`lb-generator/tests/distinct_devices.rs`), and the first of them are those
  whose windows fill the monitor.
- A profile whose screen is larger than the monitor, brought from another computer or asked for, keeps its screen; its
  largest window is that of the monitor, as if it were not maximised.
- In fullscreen a page sees the size of the monitor. For the screens that fill it that is the model's own; a screen of
  another size is contradicted there.
- Profiles made before this keep the screen they have.
- `engine/build/visible_screen_check.py` compares what a page reads with the model for a smaller screen, for the
  monitor at 125 % and for a larger one.
