# 0012 — Profiles differ in WebGL by the graphics driver's anisotropic filtering, and by nothing else on one GPU

- Status: accepted
- Date: 2026-12-23

## Context

ADR 0010 leaves WebGL to "driver-like GPU settings" instead of noise. Two computers with one GPU draw a WebGL scene
alike unless their graphics drivers are set up differently, and a value no real computer shows is worse than no
difference. So the question was which settings of a control panel change what Chrome draws through ANGLE on Direct3D 11.
Each candidate was held against Chromium's and ANGLE's sources, the profile NVIDIA's driver ships for `chrome.exe`, and
what users and browser developers reported.

| Candidate | Finding |
|---|---|
| Anisotropic filtering, NVIDIA | Changes the picture. A Windows Firefox (ANGLE on Direct3D 11, like Chrome) with NVIDIA's settings went through one by one: this one alone changes it, from 2x up (Mozilla bugs 1491237, 1496318, 1624678). NVIDIA's profile for Chrome carries nothing against it. The panel's image setting "Balanced" chooses 4x and "Quality" 8x, the list goes to 16x; the default is "application-controlled". An older report (bug 1081148, 2014) saw Internet Explorer and Chrome unaffected; it was closed without a cause |
| Anisotropic filtering, AMD and Intel | Reports contradict each other for AMD and are missing for Intel: not used |
| Multisampling (count, override, "enhance", MFAA, FXAA) | Every Chrome on Windows asks for four samples (`msaa_sample_count`) at Direct3D's standard positions, so `SAMPLES` is 4 on every PC; NVIDIA's profile for Chrome treats an override as application-controlled. FXAA and MFAA act when a program presents, not on what a page reads back |
| Texture filtering quality, sample and trilinear optimisation | Shortcuts inside the driver that Direct3D has no words for; no report of Chrome changed by them |
| LOD bias (allow / clamp) | ANGLE asks for a bias of 0: there is nothing to allow or clamp |
| Dithering | Direct3D 11 has none and no control panel offers one |
| Another ANGLE backend | Shows in the renderer string and is rare: another GPU set, not a setting |

Measured on an NVIDIA GPU in Chrome 159 (a level the page itself asks for makes the same Direct3D sampler): the level
changes only pictures in which a linearly filtered texture is squeezed more along one axis than along the other.
Pictures without textures, and textures drawn 1:1, enlarged or reduced evenly, are the same bit for bit.

## Decision

- `lbp/1` `device` gets an optional `graphics_driver`: `{"anisotropic_filtering": "x2" | "x4" | "x8" | "x16"}`. Absent
  means the driver's default, which most profiles keep and every older profile has.
- The generator names a level for one NVIDIA profile in twenty (an estimate: there is no public data; 16x first, then the
  "Quality" slider's 8x, the "Balanced" slider's 4x, rarely 2x). The validator refuses it for any other GPU
  (`gpu.driver_filtering_matches_gpu`). A profile "like this computer" names none: the computer's own driver decides.
- The engine applies the level where the driver does, to the sampler itself: at `CreateSamplerState` in ANGLE's
  Direct3D 11 renderer and at the sampler descriptions of Dawn's Direct3D 11 and 12. A sampler that filters linearly in
  both directions, or anisotropically at any level, becomes anisotropic at the driver's level; point, mixed, comparison
  and minimum / maximum samplers stay. Nothing is changed after rendering, so the screen and every read-back agree, and
  no answer a page can ask for changes: a driver does not tell a program what it overrides.
- A driver acts on a whole program, so the level belongs to the host (this extends ADR 0008): the service puts it in the
  host's environment, `LUZARIX_ANISOTROPIC_FILTERING` = `2` `4` `8` `16`, from where the GPU process reads it once.
  WebGL 1 and 2, WebGPU, canvas 2D on the GPU and the compositor follow it in the window, frames and workers alike. The
  engine refuses a context whose model names another level than its host has (`not_supported`), as it does for the
  gateway; a pooled host serves contexts of one level.

## Consequences

- Additive contract change; a host without the variable makes the samplers Chrome makes.
- Most WebGL hashes in use draw untextured triangles or textures without filtering. They stay equal for profiles that
  share a GPU, as they are equal on real computers that share one. What tells such profiles apart is the rest of the
  model; another WebGL hash needs another GPU.
- With `LINEAR_MIPMAP_NEAREST` Direct3D 11 cannot say "anisotropic, nearest mipmap"; the engine blends the mipmaps, as
  ANGLE does when a page asks for a level itself. A driver may keep the nearest one.
- Two points rest on reports, not on a measurement of a computer whose panel is set: that Chrome is affected as Firefox
  is, and that the setting reaches Direct3D 12 (WebGPU). `engine/tests/surfaces/texture_filtering/page.html` opened in an
  untouched Chrome before and after setting the panel answers both; the rule sits in one function
  (`luzarix/core/gpu/driver_filtering`).
- `diagnostics.disabled_surfaces: ["webgl"]` leaves the filtering to the computer's own driver too.
