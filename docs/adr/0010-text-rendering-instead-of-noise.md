# 0010 — Profiles differ in how their system draws text, not by noise after rendering

- Status: accepted
- Date: 2026-12-19

## Context

Profiles on one computer must not share a canvas fingerprint, and every value a profile shows must be one a real
machine produces (owner, 2026-12-19: "trusted" uniqueness, not a copy of another antidetect browser). Until now the
engine changed pixels after rendering (edge noise ported from Fury). Detection sites catch that in every form:
anti.bot reads one scene through seven paths (`getImageData`, `drawImage` to another canvas, PNG, `createImageBitmap`,
`VideoFrame`, an upscale, WebGL read-backs) and compares them, renders scenes whose exact pixels it computes itself,
and recognised our profile as "Fury" by the noise; CreepJS reported "rgba noise"; our own trap of pixels painted one
by one caught the reworked rule on a gradient. Real machines do differ in canvas text, through the system's text
settings: on Windows Chrome reads font smoothing (on / off, ClearType / standard) and, where the user ran the
ClearType tuner, DirectWrite's enhanced contrast and gamma (`ui/gfx/font_render_params_win.cc`,
`FontUtilWin::GetTextParameters`) into `RendererPreferences`, from which the renderer sets
`skia::LegacyDisplayGlobals` — the `SkSurfaceProps` of every text raster, DOM and canvas, CPU and GPU raster alike.

## Decision

- `lbp/1` `device` gets `text_rendering`: `smoothing` (`cleartype`, `standard`, `off`; default `cleartype`),
  `pixel_structure` (`rgb`, `bgr`, `flat`; default `rgb`) and an optional `tuned` {`contrast`, `gamma`} — DirectWrite's
  enhanced contrast (0–1) and gamma (1.0–2.2) as the ClearType tuner leaves them; absent means never tuned (Skia's
  defaults, as on most PCs). A macOS model has no Windows text settings: its `text_rendering` is absent.
- The generator draws the values from the catalogue's distribution (`text_rendering` records: most PCs untuned, the
  tuner's steps for the rest), so profiles differ while every combination is a real Windows configuration; the
  validator keeps the ranges. It draws ClearType only (2026-12-26): greyscale and switched-off smoothing are what Windows
  sets for remote desktops and virtual machines, so a site would take the computer for one.
- The engine applies them in the browser process, right after Chrome reads the system's settings into a page's
  `RendererPreferences` (`antialiasing`, subpixel rendering and positioning, `text_contrast`, `text_gamma`), for every
  page of the profile; Chrome carries them to every renderer and raster path itself. Nothing is changed after
  rendering, so every read-back path agrees and exact scenes stay exact.
- Post-render canvas noise is retired with WU-B2-20; WebGL and audio follow the same rule in their own units
  (driver-like GPU settings, the audio device's parameters).

## Consequences

- Additive contract change: profiles without `text_rendering` render as the host does (as before, without noise).
- The DOM's text and the canvas's text of a profile agree, as on a real PC; two profiles with other settings draw
  text differently in both.
- Uniqueness of the canvas alone is bounded by the real configurations; the other surfaces of the model add to it,
  and profiles that share a configuration look like two real PCs that share it.
- 2026-12-19, the values themselves: the tuner writes `FontSmoothingGamma` 1000–2200 in steps of 200 and
  `EnhancedContrastLevel` 0, 50, 100, 200, 300 or 400 (Chrome clamps the contrast to 0–1), starting from the current
  settings, so its defaults (gamma 1.4, contrast 0.5) are the most common outcome; a PC that never ran it keeps RGB
  order and Skia's values. The generator draws exactly these outcomes for about one profile in seven (an estimate):
  a uniform spread over tenths (0.7 / 1.4 in the owner's test) is no real outcome and was labelled "Octo".
- 2026-12-23, the noise code is gone (WU-B2-20 part 2): canvas, WebGL `readPixels`, audio samples and client rectangles
  are Chrome's own in every profile, and the renderer no longer receives the seed. `lbp/1` keeps `noise.seed` (the
  profile's salt); the switches `canvas`, `webgl`, `audio` and `client_rects` of older profiles, templates and transfer
  files are read and ignored, and never written, so those files stay valid. A profile "like this computer" draws as
  the computer does: several of them look like one PC.
