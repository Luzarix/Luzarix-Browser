# Engine control `lbc/1`

`lbc/1` is the channel between the service `lbd` and each **engine host** — one `luzarix-browser` process tree that
runs one profile (`isolated`) or several (`pooled`). The service is the engine's only client: API clients talk to the
service ([`api.md`](api.md)), never to an engine. The service owns identifiers, client rights, parameter checks, the
device model and the network; the engine executes.

- Schema: [`control.schema.json`](control.schema.json) — generated from the Rust crate `lb-control`.
  Regenerate: `LB_WRITE_SCHEMAS=1 cargo test -p lb-control --test schema` (in `service/`).
- Tables: `x-lbc-methods` (the service calls the engine), `x-lbc-engine-methods` (the engine calls the service),
  `x-lbc-events` (the engine notifies the service).
- Examples — arrays of `{"from": "service" | "engine", "message"}`, checked message by message:
  [`control-host-start.json`](examples/control-host-start.json),
  [`control-page-and-frames.json`](examples/control-page-and-frames.json),
  [`control-digest.json`](examples/control-digest.json).

## Version

`major.minor`, currently **1.0**. The engine lists the versions it speaks in `host.hello`; a service and an engine of
one release speak the same major version. On a mismatch the service answers `incompatible` and offers an engine
update. Features are enabled by the engine's **capabilities**, never by its version number.

## Transport and token handover

| OS | Channel | Access |
|---|---|---|
| Windows | named pipe `\\.\pipe\luzarix-browser-host-<host uuid>`, created by the service per host | the access list grants the user only |
| macOS | Unix socket in the service's runtime folder, created per host | mode `0600` |

1. The service creates the channel and a random one-time token, then starts the engine with two environment
   variables (never on the command line): `LUZARIX_BROWSER_CONTROL_CHANNEL` (the channel's name) and
   `LUZARIX_BROWSER_CONTROL_TOKEN` (the token). The process tree runs in a job object that ends it when the service
   closes the job.
2. The engine reads both variables and removes them from its environment before it starts any child process.
3. The engine connects and sends `host.hello` `{token, engine_version, versions, capabilities, pid}`. A wrong token
   closes the channel; the token is accepted once.
4. The service answers with the chosen version and the initial log levels; the engine sends `host.ready` once the
   browser process accepts contexts.

Framing is that of `lba/1`: JSON-RPC 2.0, one UTF-8 message per line, at most 4 MiB, pipelined, matched by `id`. Both
sides send requests (each numbers its own ids). Binary data never travels in messages: frames go through rings and
textures ([`frames.md`](frames.md)), screenshots through files or shared memory. Errors use the `lba/1` error object
and kinds; the service passes the engine's errors of passed-through calls to the client unchanged.

## Host

| Method / event | Direction | Params → result | Notes |
|---|---|---|---|
| `host.hello` | engine → service | `{token, engine_version, versions, capabilities, pid}` → `{version, log_levels}` | First message |
| `host.ready` | event | `{}` | Contexts may be opened |
| `host.stats` | service → engine | — → `{processes: [{pid, kind, memory_bytes, cpu_percent, profile?}]}` | Every process of the host with its private memory and its processor time over one second (100 = one core), so the answer takes that second. `kind`: `browser`, `gpu`, `network`, `renderer`, `utility`, `other` |
| `host.log_level` | service → engine | `{category, level}` → `{}` | Turns the engine's log up or down while it runs. Its messages have no categories of their own: only `*` changes anything |
| `host.shutdown` | service → engine | `{timeout_ms}` → `{}` | Closes every context with a flush and exits; the service ends the job after the timeout. From the start of a stop the job's processes have Windows' high priority class: on a computer without a free processor a stop took 21 to 70 seconds without it and 1 to 24 with it (what Chrome does at background priority stays slow) |
| `host.child_crashed` | event | `{pid, kind, exit_code, profile?, pages?, dump?}` | A process that ended without being asked. A renderer's `pages` are the crashed tabs: the service tells its clients `page.crashed` for each. The engine starts the GPU and network processes anew by itself; the host itself crashing is seen by the service as a closed channel. Check: `engine/build/processes_check.py` |
| `host.warning` | event | `{category, message, profile?}` | Goes to the service's log. Never secrets or cookie values |
| `host.windows_closed` | event | `{profile}` | The user closed the last window of the profile in a visible host: the service stops the profile as `profiles.stop` does (the closed window stays in the session for the next start) |

Capabilities: `pooled_contexts`, `offscreen_window`, `ring_frames`, `gpu_texture`, `video_encode`, `tracer`,
`input_schedule`, `profile_data_key`, `software_session_keys`, `portable_preferences`, `cdp`, `extensions`.

## Contexts

One browser context per profile, named by the **profile's id** in every later call.

| Method | Params → result | Notes |
|---|---|---|
| `contexts.open` | `{profile, model, network, data_key, paths, settings}` → `{}` | Opens restored tabs and start pages (the first of these is the one seen, as in Chrome) |
| `contexts.close` | `{profile, flush?}` → `{}` | `flush` (default) writes cookies, storage and the session first |
| `contexts.flush` | `{profile}` → `{}` | Writes cookies, storage and the session now |
| `contexts.compact` | `{profile}` → `{before_bytes, after_bytes}` | Writes the LevelDB databases of the open profile anew; see below |
| `contexts.digest` | `{profile}` → `ContinuityDigest` | See below |

- **`model`** — the resolved device model: the profile's `device` section ([`profile.md`](profile.md)) with every
  `"auto"` resolved (`languages`, `timezone`, `geolocation` — absent when blocked, `keyboard`, `webrtc` in effect,
  `public_ips`, `quic`), the catalogue sets expanded (`gpu` and `voices` as catalogue documents — the GPU set carries
  `vram_mb`, its dedicated video memory in MiB as DXGI reports it, which decides Chrome's built-in AI —, `keyboard_keys`: what
  every key of the layout types, dead keys and AltGr included —, `fonts` as the full family list including the user's
  own fonts), `noise`, `behavior` and `disabled_surfaces`. The engine computes every
  surface from this and from nothing else.
- **`network`** — `{gateway, token}`: the gateway's `127.0.0.1:<port>` and the SOCKS5 user name of the profile's
  route. The engine opens TCP and UDP sockets to this address only and never resolves names itself.
  Until contexts get their own network a host's network is set at its start: the engine refuses a
  context whose gateway differs (`not_supported`), and an official engine without a gateway refuses every context.
- **Graphics driver** — a driver's control panel acts on a whole program, so the level of `device.graphics_driver` comes
  with the host's start too: `LUZARIX_ANISOTROPIC_FILTERING` = `2`, `4`, `8` or `16` in its environment, absent for the
  driver's default (ADR 0012). The engine refuses a context whose model names another level (`not_supported`); with the
  surface `webgl` disabled the model counts as naming none.
- **`data_key`** — the profile's 32-byte data key (base64): the engine encrypts cookies, passwords and the other
  encrypted fields with it, so a profile moves to another computer without re-encryption. It is a secret: the types
  never print it, the engine never logs it.
  The first context's key is the host's key: in an isolated host it encrypts every encrypted field (Chrome's key
  provider waits for it); each context's cookies are also encrypted with its own key (pooled hosts).
- **`paths`** — `user_data` (the profile's `user-data` folder; Chromium's profile is its `Default`), `downloads`.
  The host itself runs on a user data folder of its own (`--user-data-dir`, `host-data/<profile id>` in the
  service's data folder): Chrome loads a start profile there before any context is open, so the profile's
  network context and services are made only after its model and key have arrived.
- **`settings`** — `window_mode`, `restore_session`, `urls`, `extensions`, `extension_changes`, `blocking`,
  `system_clipboard`. `extensions` and `extension_changes`: see [Extensions](#extensions). The window
  mode is the host's: the service starts the host with it (`--luzarix-window=offscreen|visible`), because Chromium
  picks its screen and window classes at start. An offscreen host takes the first context's primary model screen
  (bounds and work area in CSS pixels, device pixel ratio, colour depth, refresh rate) before any window exists. In a
  visible host the monitors stay as they are for the browser; its pages are told of the model's screens, and its
  windows are no larger than those hold. The service starts it with the scale of the model's screen
  (`--force-device-scale-factor`, [ADR 0022](../development/adr/0022-a-visible-window-has-the-profile-s-screen.md)).

### Compaction

`contexts.compact` runs what Chrome runs after "Clear browsing data": Local Storage, the service workers' registrations
and the index of the file systems are written anew without overwritten and deleted records, which LevelDB otherwise keeps
on the disk for long. Everything current stays, open pages go on, and a run cut off leaves the old database in place, so
a loading page is no reason to refuse. IndexedDB compacts itself when a database closes; SQLite files are compacted by
the service, on the copies of an export ([`transfer.md`](transfer.md)); caches belong to an exact copy and stay. The
service calls it at every orderly stop, before the digest. Check: `engine/build/continuity_check.py`.

### Extensions

| Method | Params → result | Notes |
|---|---|---|
| `extensions.list` | `{profile}` → `{extensions}` | Id, name, version, on or off, pinned, folder; without the browser's own |
| `extensions.install` | `{profile, package: {id, key, folder, from_store?}, enable, pin?}` → extension | The engine moves `folder` into the profile and answers when the extension is installed |
| `extensions.update` | `{profile, extension, enabled?, pinned?}` → extension | |
| `extensions.remove` | `{profile, extension}` → `{}` | With its data |

The service checks a package, works out its id and public key and lays its files into the profile's `user_data` folder
(`Extension Packages/<id>`); the engine installs it with Chrome's own installer ([ADR 0013](../development/adr/0013-extensions-of-a-profile.md)).
At `contexts.open`, right after the profile's data are loaded and before any extension code runs, the engine switches
off every installed extension that `settings.extensions` does not list and switches on the listed ones that only the
user had switched off. Then it does what `settings.extension_changes` says (`remove`, `install`, `pin`, `unpin`) and
opens the tabs. A package that cannot be installed is a `host.warning`, not a failed start. `extensions.changed` follows
every change with the ids that are on, whoever made it, Chrome's own updater included (extensions from the store only,
`engine/patches/luzarix/80-extensions/README.md`). Checks: `engine/build/extensions_check.py`,
`extension_updates_check.py`.

### Continuity digest

What a site can recognise a profile by, without any value: per signal group of the parity set a SHA-256
(`surfaces`); every cookie's shape (`domain`, `name`, `path`, `partition_key`, `session`, `expires_minute`, `created`,
`http_only`, `secure`, `same_site`, `priority`); per origin the storage kinds present and a hash over what is there
(Local Storage, IndexedDB; the storage of an origin embedded in another site counts as its own); a hash
of the site settings (permissions, remembered Client Hints); `connections`: what the browser remembers of the way to a
site (`strict_transport` — HTTPS only, `alternative_service` — HTTP/3), each as a hash with its expiry, read from the
profile's files; the catalogue sets; the engine version.
The service writes it into a transfer file and compares it with a digest taken at the recipient's first start
([`transfer.md`](transfer.md)).

## Page-level groups

The engine serves these groups of `lba/1` with **the same method names, params and results**: `pages`, `input`,
`clipboard`, `tracer`, `frames`, `cookies`, `storage`, `downloads`, `dialogs`, `permissions`,
`network`, `script`. Two groups are the service's own: `stream` opens a ring with `frames.open` and encodes it
([`frames.md`](frames.md), "Video stream"), `automation` keeps the sockets of DevTools clients (below). In `lbc/1` their `profile` member always holds the profile's id (the service has
resolved the client's selector) and `page` holds the host's page id. The engine sends the matching events unchanged:
`page.*`, `dialog.opened`, `download.*`, `extensions.changed`, `tracer.changed`, `frames.stats`, `network.request`.

`tracer.snapshot` is always asked for as JSON: the service makes the text forms and the diffs from the model
([`tracer.md`](tracer.md)). An offscreen host has a clipboard of its own, taken before anything asks for one; visible
windows use the computer's (`settings.system_clipboard` says which). The page methods and events are checked by
`engine/build/pages_check.py`.

Downloads are saved without a question. In an offscreen window nobody could answer Chrome's "Keep" about a file type or
an insecure address, so such files are kept too (nothing opens them); a visible window asks its user as Chrome does.
Permission prompts of an offscreen window are asked as in a visible one and told as `dialog.opened`. The system's own
location switch does not count: a site with the permission gets the profile's position whatever this PC has set.
`network.request` is made of the record Chrome's renderers keep of each load anyway: no request is intercepted, waits or
takes another way because of the log. `worker` names the worker that made a request (`dedicated`, `shared`, `service` and
the address of its script), the loading of its own script included; a dedicated worker's requests also name the page it
belongs to, shared and service workers belong to none. A request of a page that its service worker answers is told twice
when the worker asks the network for it: as the page's and as the worker's. While nobody listens, renderers report
nothing about workers. Not in the log: loads that were given up (`AbortController`, a closed page), web sockets, and
Chrome's own look whether a service worker's script changed when it did not. Checks:
`engine/build/context_check.py`, `engine/build/worker_requests_check.py`.

`network.rules.set` replaces the profile's rules; the first one whose `url_pattern` is the whole address counts (`*` is
any text). They live in Chrome's own service for an administrator's headers and act where requests go to the network,
after extensions and out of a page's sight: `block` ends one with `ERR_BLOCKED_BY_CLIENT`, `set_headers` sets a header
or removes it with an empty value; frames, every kind of worker and web sockets too. A page keeps the way to the network
it was loaded with, so the first rules of a profile count for the pages loaded after them. Service workers that run at
that moment are stopped, as Chrome does with idle ones, and start with the rules at their next event; a shared worker
gets them when its last page is gone and it starts anew. WebTransport and WebRTC are connections, not requests: no rule
is about them. Without rules nothing stands between a page and the network. Checks: `engine/build/rules_check.py`,
`engine/build/worker_requests_check.py`.

`script.evaluate` runs a script in the renderer as one of the page's own `<script>`s would run, not through `eval`: a
page's policy may forbid `eval` and report it, and a page may put a function of its own in its place. The names a
script declares with `const`, `let` or `class` are its own, so the same script can run again. The answer comes the
moment the script has run or its promise has settled, also when it leaves a dialog behind that opens right after it;
a script that opens a dialog itself waits, as the page does, until the dialog is answered. In the page's world
(`world: "main"`) a page sees only what the script itself does: no other name in its window, no error event, no
violation of its policy. `exception` holds what was thrown and its place as V8 tells it; the error's `stack` is not
read, which would call the page's `Error.prepareStackTrace`. Check: `engine/build/script_check.py`.

A handler of `lba/1` in the service is therefore: check the call → resolve the profile to its host → pass the call on
`lbc/1` → return the answer. Two exceptions: `input.move_to`, `input.mouse`, `input.text` and `input.wheel` of a
profile with natural behaviour (`behavior.input`), and every `input.drag`, reach the engine as an `input.schedule`
the service builds with the habits of the profile's person (`lb-humanize`); and `element.*` is the service's own (below).
The service keeps each profile's pointer position; the engine too: a press or a wheel at another place brings the
pointer there first, so a page never sees a button without the way to it. Methods about profiles, proxies, engines, fingerprints, transfer
and the service itself never reach an engine.

A schedule of the mouse is what a page can tell from a real one by its times and places (`getCoalescedEvents()`), so
the engine plays it by a precise timer, drops the places a busy window came too late for, as Windows does, and takes
points between CSS pixels to the pixel of a scaled screen. The events run before other work of the browser, as those of Windows do, and the time around a press and
between keys never shrinks: held up once, all that follows comes as much later. Check: `engine/build/pointer_check.py`.

### Acting on elements

The engine only tells where an element is and answers the page's file dialog; the service makes `element.click`,
`element.type`, `element.select` and the others of these two calls and of input schedules, so an action is what a
person could have done: the wheel turned over the element's view, the pointer moved to the element, a press, keys. No
script runs in the page and nothing is scrolled, focused or chosen from outside.

| Method | Params → result | Notes |
|---|---|---|
| `element.locate` | `{profile, page?, element}` → `{node, viewport, press?, scroller?, options}` | Where the element is now. `press`: a point a press reaches it at, by hit testing through frames, and the `area` around it where any press does (without a size only the point is sure); absent when it is out of view, covered or has no box. `scroller`: the visible box of the innermost scroller or frame around it. `options` of a `<select>`: `{value, label, selected, disabled}` |
| `input.carry` | `{profile, page?, files, x, y}` → `{}` | The pointer comes into the page's window at this point with files, its left button held, as from a file manager: the moves of an `input.schedule` drag them on, the release drops them. `conflict` while something else is dragged |
| `pages.marked` | `{profile, page?, marks: [{label, box}], format?, to?}` → `ImageResult` | The picture of `tracer.snapshot` with `marks`: the service names the boxes out of the page model, the engine draws them over its copy of the viewport |
| `element.files` | `{profile, page?, files, wait_ms?, choosing_ms?}` → `{answered}` | Gives files to the file dialog the page has open or opens within `wait_ms`, `choosing_ms` after it opened. The service asks before the click, so the dialog never appears; without this call Chrome's own dialog opens in a visible window, and an offscreen page's waits unseen. Under an offscreen dialog the page's window is not the active one (`blur`, then `focus` when it closes), as under a shown one; the pickers of the File System Access API, which this call does not answer, are cancelled after the time a person takes (1.4–4.2 s) |

The service looks at the element until it stands ready (`timeout_ms`), looks once more when the pointer has arrived — an
element that moved meanwhile is followed — and only then presses. A page too busy to answer at once keeps the pointer
waiting; after half a second of rest the hand moves a little in the same schedule as the press, as a press long after
the last move is how programs do it (`lb-humanize/src/press.rs`). A list is opened by a click and chosen from with
the arrows or its first letters, then asked what it has taken. Checks: `engine/build/elements_check.py` (the engine),
`service/tests/lb-fake-engine/tests/element_actions.rs` (the service).

**Drags.** `input.drag` is a schedule of the service: a press, the way, a rest over the target, the release; files come
in with `input.carry` first. What a page starts to drag follows the pointer inside the engine, through Chrome's own
drag-and-drop code: the page gets the events of a person's drag, with the pointer's points, and the computer's mouse
takes no part. One drag at a time in an engine host; Escape ends it. Fingers and pens (`input.touch`) enter the window
as the system's do, so taps, scrolling and pinching are Chrome's own. Check: `engine/build/drag_check.py`.

**Windows over a page.** The browser's own windows take input as on a desktop, offscreen too. An open menu takes every
event of the mouse; a press beside it closes it and reaches what is there. A press makes its window the active one: a
bubble that stays only while it is active, and the popup of an extension, close when the page is pressed. A permission
question stays until it is answered (`dialogs.answer`), and an element under it cannot be pressed before that. Pictures
of the page alone (`pages.screenshot`) do not show these windows, its frames do ([`frames.md`](frames.md)). Check:
`engine/build/menus_check.py`.

**Sites without HTTPS.** Chrome tries HTTPS first and asks its user before it loads a public site that has none: a window
of its own over a page that is blank meanwhile. `pages.navigate` fails with `navigation_failed` and says so,
`dialog.opened` of kind `insecure_site` names the site, and `dialogs.answer` presses "Continue to site" (the page loads,
and the profile remembers the site as Chrome does) or "Go back". Check: `engine/build/prompts_check.py`.

**Windows nobody sees.** A page can open windows that are Chrome's or Windows' own: the print preview, the question
whether a link may open a program, sharing, a passkey, a payment, and what it asks its user to choose: a device, a
screen to capture or to cast to, a color of the screen, an identity document. An offscreen host shows none of them. The
page meets what it would meet with a person who closes the window: it loses the focus where it does in Chrome, and after
1.4 to 4.2 seconds gets it back with Chrome's own answer (`print()` returns, `share()` rejects with `AbortError`). No
link starts a program of this computer, and a page is told only of the programs every Windows has: those the owner
installed would be the same in all profiles. File dialogs are answered with `element.files`.

**The owner's desktop.** An offscreen host leaves the computer it runs on alone and tells no page about its owner:

| | Offscreen host |
|---|---|
| Notifications | kept as the Action Center keeps them (`getNotifications()` has them), none is shown |
| Sound and speech | play at their pace, without volume |
| Media keys, taskbar jump list | not taken, not written |
| `IdleDetector` | the profile's user is at the computer, the screen is not locked |
| Client certificates of Windows | none |
| Screen wake lock | granted; the computer's own screen may go off |

A visible host is a window of the owner's desktop and has all of these as Chrome does; only its notifications are shown
by Chrome itself, because Windows shows none of a program that is not installed. Check: `engine/build/unseen_check.py`.

**Focus.** One offscreen window of a profile is active at a time, as Windows has it, and its page alone has the focus;
the focus of the computer's desktop is never touched, and the windows of another profile are not concerned. Keys go to
the active window: to a bubble while it is open. A press, a key and `pages.activate` make the window of their page the
active one, so the page of the profile's other window loses its focus. What a page sees, with the focus in a text field
before (Chrome for Testing 159; `visibilitychange` never comes, `document.activeElement` stays):

| Over the page | Opened | Closed |
|---|---|---|
| Context menu, `<select>`, date picker, suggestions | keeps the focus; `blur` of the field only when the press leaves it | nothing |
| Extension's popup, permission question, a window of the page | `blur` of the element, `blur` of the window, `document.hasFocus()` false, no `:focus-visible` | `focus` of the window, `focus` of the element |
| The same, by a press on the page | | both `focus` events come before `mousedown` |
| Script's dialog | the script stands | all four at once, after the script went on: `blur`, `blur`, `focus`, `focus` |
| Find bar (Ctrl+F) | `keydown`, then as a popup | as a popup |

`engine/build/focus_reference.json` has the events one by one, `engine/build/focus_check.py` compares an offscreen page
with them.

**Attention.** A window on the desktop may be behind the user's other programs, or minimised, while a program works in
it. From the start of a profile, and from every call that acts in one (input, `pages.open` in front, `pages.navigate`,
`pages.activate`, `cdp.send`), its windows are *attended*, until a person presses a button or a key in one of them
([ADR 0027](../development/adr/0027-a-program-works-in-a-window-in-sight.md)):

| | Attended | After a person's press |
|---|---|---|
| Active window | one of the profile's, as offscreen; the desktop's own focus is never touched | as the desktop has it |
| Covered, minimised, on another virtual desktop, the computer locked | `visibilityState` is `visible`, frames go on, `screenX`, `outerWidth` and the like stay | as in Chrome: `hidden` |
| Lists, menus, questions, further windows | open over the profile's window, under what the user has in front; over a minimised one unseen until it is back | as in Chrome |
| Another size, the whole screen | taken at the window's place among the others; a minimised one comes back under all of them | as in Chrome |
| The computer's mouse over the window | not told to a page in which a program moves the mouse | as in Chrome |
| The next call that acts | nothing changes for the page | `visibilitychange` when it was hidden, `focus`, then the press: 0.4–0.9 s later for a page that was hidden, else at once |

A tab in the background stays `hidden` in both. Check: `engine/build/attention_check.py`.

**Input before the first paint.** Chrome drops a press, a key and a wheel as long as a page has drawn nothing: a person
would not see what they press. Such input of the API waits, in its order, until the first drawing is on the screen
(`PageInput`); after ten seconds without one it fails with `timeout`. A page therefore never sees a press ahead of its
first paint, and no call gets lost without a word. Moves and releases do not wait. Every document tells of its first
drawing as soon as it is there, so a press on a page that has long been shown comes when it was asked for. Checks:
`engine/build/input_early.py`, `engine/build/pointer_check.py`.

**Keys by value.** `input.key` and the keys of a schedule name a key by `code` or by `key`, the value it gives in the
profile's keyboard layout (or else in the US one). The layouts are Windows' own (`tools/collector/keyboard_layouts.py`):
each key has its virtual key, what it types alone, with Shift, with AltGr and with both, and the characters its dead
keys compose. In what the service sends Shift and AltGr are keys of their own and `é` on a German keyboard is two
presses, the dead accent and the letter; AltGr goes as Windows sends it, a left Ctrl with the right Alt
(`alt_graph` of `modifiers`). A character of another script comes from the key a second layout has it on (`code` and
`key` together say so); one no key gives (an emoji) comes at once (`engine/build/input_check.py`).

**Input methods.** Chinese, Japanese and Korean text is typed as a person types it: Pinyin, Bopomofo in Taiwan, Latin
letters to kana to kanji, the two-set Korean keyboard (`lb-humanize` `ime/`; readings from the Unicode Han Database).
`ime` of a key event says what the press makes of the composition: `composition` after it, text it `commit`s, `passes`
when the page gets the key too. The page sees what Chrome on Windows shows it (`ui::TSFTextStore`): `Process` with key
code 229 at the press and the release, the composition events, and the space or Enter that ends it once more as
itself.

## DevTools clients

`automation.cdp.enable` gives a client of the Chrome DevTools Protocol (Playwright, Puppeteer) a WebSocket of the
**service**. The engine opens no port and gets no debugging switch: every client is a connection on this channel, and
its messages are passed on unread.

| Method / event | Direction | Params → result | Notes |
|---|---|---|---|
| `cdp.open` | service → engine | `{profile, connection}` → `{}` | Attaches a client to the browser target; the service chooses the id |
| `cdp.send` | service → engine | `{profile, connection, message, more?}` → `{}` | One command as JSON text; longer than 512 KB it goes in parts, all but the last with `more` |
| `cdp.close` | service → engine | `{profile, connection}` → `{}` | Detaches it: emulation and interception it asked for end |
| `cdp.message` | event | `{connection, message}` | An answer or an event of the protocol |
| `cdp.closed` | event | `{connection}` | The browser ended the connection |

The service answers `Browser.close` itself and stops the profile as `profiles.stop` does, with its data flushed. Tabs
and contexts a client opens belong to the profile and carry its device model.

What a page could notice of a client is closed in the engine: `navigator.webdriver` stays false, and V8 describes what
a page logs without running the page's code (`Error.prepareStackTrace`, getters planted on errors, lists and logged
objects — in Chrome they are called once a client listens to the console). Check: `engine/build/cdp_check.py`. What a
client itself does in the page's own world (`page.evaluate` of Playwright and Puppeteer, `exposeBinding`, an emulated
viewport) stays visible to a careful page: see [`playwright.md`](../guides/playwright.md).

## Fake engine

`lb-fake-engine` (a test harness of the service) implements the whole of `lbc/1`: test frames into a ring, echoed
input, a page model from recorded pages, cookies in memory. The service, the manager and the clients are tested
against it without a Chromium build.
