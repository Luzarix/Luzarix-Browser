# `lbp/1` — profile and device model

A profile is one isolated browser identity: a device model the engine presents to sites, a seed (the profile's salt),
and settings (network, start, automation). This document describes the files the service keeps for every
profile and the format of the validator's findings.

- Schema: [`profile.schema.json`](profile.schema.json) — generated from the Rust crate `lb-profile-schema`, never
  edited by hand. The root describes `profile.json`; `$defs/ProfileState` describes `state.json`;
  `$defs/ValidationReport` and `$defs/Rule` describe the validator's output and rule format.
- Examples: [`examples/profile-*.json`](examples/) — every example validates against the schema in the tests.

## Version

| Version | Date | Change |
|---|---|---|
| 1.0 | 2026-12-04 | First version. |

The file tag (`"schema": "lbp/1"`, `"schema": "lbp-state/1"`) carries the major version. Readers reject unknown
fields, so a file written by a newer service is refused by an older one with a clear error instead of being
misread; a new field, value or rule means a new contract version and an ADR. The service migrates files it owns.

Readers parse a file with the types and validate it against the schema: the types reject unknown fields and unknown
enum values, the schema adds number ranges and string patterns.

## Files of a profile

```
profiles/<id>/
├── profile.json    lbp/1        the profile below; no secrets
├── state.json      lbp-state/1  values the service resolved and pinned, counters
└── user-data/                   the engine's profile directory: Chromium's profile is user-data/Default
```

The engine host of a run gets its own user data folder `host-data/<id>/` in the service's data folder (Chrome loads a
start profile and writes `Local State` there before the service opens the profile's context); it is never part of the
profile and is removed with it.

Both JSON files are written atomically (temporary file + rename) and the previous version is kept; when a file cannot
be read (a power cut left it full of zeros), that version takes its place and the damaged file stays beside it as
`<name>.damaged`. Both travel with the profile when it is transferred to another user, so the recipient gets the same
fingerprint.

## `profile.json`

| Field | Type | Default | Meaning |
|---|---|---|---|
| `schema` | `"lbp/1"` | required | file tag |
| `id` | UUID | required | stable identifier; equals the folder name |
| `name` | string, 1–128 | required | shown to the user |
| `labels` | map key → string | `{}` | free labels for scripts and filters; keys `^[a-z0-9][a-z0-9_.-]{0,62}$` |
| `folder` | string | none | folder in the manager |
| `tags` | strings | `[]` | search and bulk actions |
| `color` | `gray` `red` `orange` `yellow` `green` `teal` `blue` `purple` `pink` | none | colour mark |
| `notes` | string | `""` | free text |
| `revision` | integer | `0` | grows by one on every saved change |
| `device` | object | required | the device model (below) |
| `locale` | object | all `auto` | languages, time zone, geolocation |
| `network` | object | direct, modes `auto` | the way to the internet and UDP behaviour |
| `noise` | object | required (`seed`) | the profile's seed |
| `behavior` | object | `natural` input | how input reaches the page |
| `start` | object | offscreen, restore session | what happens at start |
| `automation` | object | CDP off | automation interfaces |
| `diagnostics` | object | empty | switches for finding engine problems |
| `locks` | field paths | `[]` | fields the user fixed by hand (`device.cpu.cores`, `device.screens[0]`, `locale.timezone`; at most 64): a tool that generates the model again keeps them, and so does the service when it gives a profile the fonts and voices of its exit's language (ADR 0009) |

### `device` — the device model

The engine computes every fingerprint surface (user agent, Client Hints, screen, WebGL, fonts, …) from this one
model; no surface value can be set around it. Sizes are CSS pixels — the values the page reads.

| Field | Default | Meaning |
|---|---|---|
| `os` | required | `name` (`windows`, `macos`), `version` (`10`, `11`; macOS major), `build` (`26100`; `15.5.0`), `arch` (`x86_64`, `arm64`), `bitness` (64) |
| `browser` | `chrome`, `engine` | brand and version; the version is always the version of the engine that runs the profile |
| `cpu.cores` | required | `navigator.hardwareConcurrency` |
| `memory_gb` | required | installed memory; `navigator.deviceMemory` is derived the way Chrome rounds it |
| `gpu` | required | catalogue GPU set (below): ANGLE strings, WebGL parameters, WebGPU adapter, media capabilities |
| `screens` | required, 1–4 | the first is the primary display: `width`, `height`, `left`, `top`, `avail_*`, `dpr`, `color_depth` (24), `refresh_hz` (60), `gamut` (`srgb`), `hdr`, `internal` |
| `window` | fill the primary display's available area | outer `width`, `height`, `x`, `y`, `frame` (`windows-10`, `windows-11`, `macos`), `maximized` |
| `audio` | 48000 Hz, 2 channels | `sample_rate`, `max_channel_count` |
| `media_devices` | 1 / 1 / 1 | `cameras`, `microphones`, `speakers`; ids are salted per profile and site |
| `fonts` | required | catalogue font set of the OS and its language packs |
| `user_fonts` | `[]` | font families the user imported from their own licensed system |
| `voices` | required | catalogue voice set of the OS and language |
| `keyboard` | `auto` | layout (`en-US`, `ru-RU`); `auto` is the usual one of the exit's country, pinned like the languages (or that of the first language when those are fixed) |
| `touch_points` | 0 | `navigator.maxTouchPoints`; `pointer` / `hover` and touch events follow |
| `battery` | `"none"` | `"none"` (desktop) or `{ "level_percent", "charging" }` (laptop) |
| `storage_gb` | required | disk size; the storage quota follows |
| `theme` | light, no preferences | `color_scheme`, `reduced_motion`, `contrast`, `forced_colors`, `inverted_colors` |
| `text_rendering` | as the host draws text | Windows: `smoothing`, `pixel_structure`, `tuned` (`contrast`, `gamma`) — the system's text settings (ADR 0010) |
| `graphics_driver` | the driver's defaults | `anisotropic_filtering` (`x2`, `x4`, `x8`, `x16`): the level an NVIDIA control panel forces on every program (ADR 0012); it changes WebGL, WebGPU and canvas pictures of textures squeezed along one axis, and nothing a page can ask for |

**Catalogue sets** are referenced as `{ "set": "<id>", "version": <n> }`. The version is pinned in the profile, so a
catalogue update never changes the fingerprint of an existing profile; the catalogue keeps every published version.

### `locale` and `"auto"`

`languages` (a list of 1–10 BCP 47 tags), `timezone` (IANA name) and `geolocation` accept `"auto"`. The service
resolves `auto` values from the country of the exit IP at the first start, pins them in `state.json` and does
not recompute them by itself: when the exit country changes, the user is warned and decides. The languages are those
Chrome itself starts with on a computer of that country (`de-DE, de, en-US, en`; `es-419, es` in Mexico; `ja, en-US, en`
in Japan), and its interface locale — the default of `Intl` — is the matching one (`de`, `es-419`, `ja`). With `auto`
languages the font and voice sets chosen by language follow them at the same moment, before the first run. `geolocation` is
`"auto"`, `"block"` (every request denied) or fixed `{ "latitude", "longitude", "accuracy_m" }`.

### `network`

Every connection of the engine goes through the service's gateway. `proxy` is the id of an entry in the service's proxy
list. `tor` sends the profile through the Tor network: `{}` with an exit in any country, `{"country": "DE"}` in this one
([`network.md`](network.md#tor)). The two exclude each other; without either the route is direct. A proxy or a Tor
network that cannot be reached is an error, never a direct connection. A version of the program that does not know `tor`
refuses the profile.

| `webrtc` | What sites see |
|---|---|
| `auto` (default) | as Chrome on the route: real UDP through the proxy, and a network that blocks UDP when the proxy carries none |
| `proxy_udp` | real UDP through the proxy; candidates carry the proxy's exit IP |
| `tcp_only` | like Chrome under the policy `disable_non_proxied_udp` |
| `disabled` | no candidates, like Chrome under an enterprise policy |
| `direct` | plain WebRTC; valid only on a direct route |

`quic` is `auto` (on when the proxy carries UDP — what Chrome does when UDP is unavailable) or `disabled`.
`blocking` optionally stops `images`, `media` or `fonts` from loading to save traffic.

### `noise`

`seed` is 32 random bytes in base64: the profile's salt. Every choice drawn for the profile comes from it with domain
separation, so it is the same on every computer: the position near the exit's city, the rhythm of human-like input,
the processors its renderers run on, the pace of the on-device model's download. Nothing is noised after rendering
(ADR 0010): profiles differ inside rendering, as real PCs do (`device.text_rendering`, `device.graphics_driver`). The switches
`canvas`, `webgl`, `audio` and `client_rects` of older files are read and ignored, and never written.

### `behavior`, `start`, `automation`, `diagnostics`

- `behavior.input`: `natural` (human-like paths and timings: the habits of the hand come from
  the seed, every movement is drawn anew) or `direct`.
- `start.window_mode`: `offscreen` (default; the same window code without a desktop window, frames go to API
  clients) or `visible`. There is no headless mode.
- `start.restore_session` (default `true`): tabs come back and session cookies survive a stop. Without it Chromium
  deletes session cookies at exit and many sites lose the sign-in after a stop or a transfer.
- `start.urls`: pages opened after the restored tabs; `start.extensions`: ids of installed extensions that are on.
- `automation.cdp`: opens the DevTools endpoint for Playwright and Puppeteer at every start (off by default); its URL
  is `cdp_url` of `profiles.get`.
- `diagnostics.disabled_surfaces`: surfaces (names as in [`surfaces.md`](surfaces.md)) the engine leaves native —
  for bisecting an engine problem only; the validator reports any entry as an error.

## `state.json`

Written by the service only.

| Field | Meaning |
|---|---|
| `schema` | `"lbp-state/1"` |
| `profile_id` | the profile |
| `revision` | grows by one on every write |
| `resolved` | pinned values of `auto` settings: `at`, `proxy` or `tor` (the route they were resolved through), `exit` (`ips`, `country`, `city`, `udp`), `languages`, `timezone`, `geolocation`, `keyboard`, `webrtc` (mode in effect), `quic` |
| `highest_engine` | highest engine version that ever ran the profile; an older engine never runs it |
| `counters` | `starts`, `run_seconds`, `last_started_at`, `last_stopped_at` |
| `transferred` | set when the profile was handed over ("move" transfer): `at`, `to`; the profile does not start until it is reclaimed |

## Validator

The validator checks the consistency of a profile before it starts. Rules are data in this format; their checks are
code of the validator.

- **Rule** — `id` (dotted words, `gpu.angle_backend_matches_os`), `level`, `message_key` (key in the message
  catalogues, English and Russian at least), `fields` (paths the rule reads, `device.screens[0].dpr`).
- **Level** — `error` (the profile starts only after the user confirms), `warning` (lowers the score), `info`.
- **Report** — `score` (0–100; 100 without findings) and `findings`, errors first. A finding names its `rule`,
  `level`, `message_key`, the `field` and `args` for the message placeholders.

Examples of rules: on macOS the WebGL renderer must have the ANGLE Metal format; on Windows it must name Direct3D 11;
core and memory counts must be plausible for the device; DPR typical for the OS; the Client Hints platform version
matches the OS build; time zone and languages match the exit country (`warning`); fonts and voices match the OS and
language; the window fits the available area; the WebRTC mode fits the route's UDP support; a profile of an OS other
than the host's gets a `warning` listing the weak signals; another profile that sites can take for the same computer
gives a `warning`, one with as many processors behind the same proxy an `info` (ADR 0018); a route through Tor gives an
`info`, because sites recognise it.

## Regenerating the schema

```
cd service
LB_WRITE_SCHEMAS=1 cargo test -p lb-profile-schema --test schema
```

Without the variable the same test fails when the checked-in schema differs from the types.
