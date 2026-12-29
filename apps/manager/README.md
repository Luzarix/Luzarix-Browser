# Luzarix Browser Manager

The desktop manager of Luzarix Browser (Tauri 2, React 19, TypeScript, Tailwind 4, Radix, lucide, Geist). It is a
client of the per-user service `lbd` and keeps no profile library of its own: every action is an `lba/1` call
([`docs/reference/api.md`](../../docs/reference/api.md)), and the window stays current through the service's events.

## Run it

```
npm install                 # once
npm run app:try             # the manager against a development service with the fake engine (no browser window)
npm run app:try -- --arriving   # the same without an engine: one comes slowly from a test channel, every time anew
npm run app                 # tauri dev (hot reload) against the service of this user
```

`app:try` builds `lbd`, `lbctl` and `lb-fake-engine` of the service workspace and the manager with its interface inside
(no local web server), then starts it with a data folder (`%LOCALAPPDATA%\Luzarix Browser (try)`) and an API endpoint of
its own, so an installed Luzarix Browser is never touched. Profiles started there run the fake engine: their status
goes to Running, but no browser window opens.

The manager finds `lbd` next to its executable, or at `LB_LBD`, and starts the service when none runs.

## Layout

```
src/app/            the window: providers, title bar, the sidebar with the language menu
src/features/       one folder per screen (profiles, service); a feature imports shared/ and i18n/ only
src/shared/api/     typed calls of the Rust commands, one file per lba/1 group, and the service's events
src/shared/styles/  the look, the one of the Luzarix website: tokens.css (colours, hues, radii, shadows), surfaces.css (what
                    things stand on), motion.css
src/shared/ui/      the manager's own kit on those tokens (button, icon plate, card, chip, fields, select, switch, segmented,
                    tabs, dialog, confirm, messages, menu, empty and loading states)
src/i18n/           en.json, ru.json (flat keys, plural forms as <key>_<category>) and the provider
src-tauri/src/      service/ (the link to lbd, whole lists, bulk actions, events), commands/ (one file per group)
```

Rules of the look: depth is lightness (the ground is darkest, a dialog lightest, a field sunken); a hue has a meaning
(the page, a state) and comes from `data-hue`, never as a colour in a screen; a screen adds no style of its own where the
kit has one. Answers take 120 ms at most, only `transform` and `opacity` move, nothing moves by itself, and
`prefers-reduced-motion` stops the rest.

## Checks

```
npm run typecheck && npm run lint && npm test       # TypeScript, eslint (size and import rules), vitest
cd src-tauri && cargo fmt --check && cargo clippy --all-targets --locked -- -D warnings && cargo test --locked
```

`ci/check.ps1` runs them with the rest of the repository. Rust build output goes where `CARGO_TARGET_DIR` (or an
uncommitted `.cargo/config.toml`) points: the sources may live on a disk that is poor at build trees.

## Interface checks

Debug builds open the window's web view to DevTools on port 9344 (`LUZARIX_BROWSER_MANAGER_DEBUG_PORT`, `0` turns it
off). Tests drive the interface through it (`tests/ui/`); never through the real mouse. To look at the interface element
by element, start a debug build with `LUZARIX_BROWSER_MANAGER_INSPECT=1`: DevTools open beside the window, and the right
button offers "Inspect". Every `manager-ui` run keeps its debug build as the artifact `manager-debug`.

- Web views are created from `async` commands only (a synchronous command runs on the UI thread, where a new web view
  never loads on Windows).
- Close the application gracefully (its window's close button, or `WM_CLOSE`) before rebuilding its Rust side.
