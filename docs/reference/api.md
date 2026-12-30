# Service API `lba/1`

`lba/1` ("Luzarix Browser API") is how programs use Luzarix Browser: the manager, `lbctl`, the client libraries, the
MCP server and third-party applications all talk to **`lbd`**, the per-user service that owns profiles, proxies and
engine versions. The service drives the engines over its own channel (`lbc/1`, [`control.md`](control.md)); clients
never talk to an engine directly.

- Schema: [`api.schema.json`](api.schema.json) — **generated** from the Rust crate `lb-api`; never edit it by hand.
  Regenerate: `LB_WRITE_SCHEMAS=1 cargo test -p lb-api --test schema` (in `service/`).
- The schema carries two tables for validators and clients: `x-lba-methods` (method → params and result schemas) and
  `x-lba-events` (event → payload schema). Profile documents inside messages are `lbp/1`
  ([`profile.md`](profile.md)); page models are `lbt/1` ([`tracer.md`](tracer.md)).
- Examples — arrays of `{"from": "client" | "server", "message"}`, every message checked by the tests:
  [`api-create-start-open-snapshot-stop.json`](examples/api-create-start-open-snapshot-stop.json),
  [`api-errors-and-force.json`](examples/api-errors-and-force.json),
  [`api-export-import.json`](examples/api-export-import.json).

## Versioning

`major.minor`, currently **1.0**. A minor version adds methods, events or optional members; a major version is
anything an existing client could break on. Every change of either kind is recorded in an ADR. The client lists the
versions it speaks in `session.hello`; the service picks the highest common one or fails with `incompatible`.

## Transport

| OS | Endpoint | Access |
|---|---|---|
| Windows | named pipe `\\.\pipe\luzarix-browser-<user SID>` | the access list grants that user only; remote clients are rejected |
| macOS | Unix socket `~/Library/Application Support/Luzarix Browser/lbd.sock` | mode `0600` |

- One JSON message per line: UTF-8, terminated by `\n`, at most 4 MiB. Requests may be pipelined; responses come in
  any order and are matched by `id`. Many clients may be connected at once.
- Large data never travels in messages: frames go through shared-memory rings, GPU textures or a video stream
  ([`frames.md`](frames.md)); screenshots, PDFs and exports are inline base64 up to the limit or written to a file
  (`to: {"file": "<path>"}`).
- **Remote access** (WebSocket) is off until the user enables it: see [below](#remote-access).
- **A portable copy** has a service of its own ([ADR 0028](../development/adr/0028-archives-beside-the-installer.md)):
  while a folder `Luzarix Browser Data` lies beside `lbd`, the data are in it, and the pipe is
  `\\.\pipe\luzarix-browser-<user SID>-<copy>`. `<copy>` is the first 16 hexadecimal digits of the SHA-256 of that folder's
  path in UTF-8, the path as Windows stores it (`GetFinalPathNameByHandle` without `\\?\`). A client talks to the copy of
  the `lbd` it would start. `LB_DATA_DIR` and `LB_API_ENDPOINT` go before this.
- **Starting the service.** A client that finds no endpoint starts `lbd` (`LB_LBD`, the PATH, or the installed program
  in `%LOCALAPPDATA%\Programs\Luzarix Browser`) and retries for up to 10 s. A second `lbd` finds the endpoint taken and
  exits. The service exits after a quiet period (`idle_exit_minutes`, 5 by default) with no running profile and no
  connected client, unless it listens to the network, that of a portable copy after ten seconds; when the user signs out or the computer shuts down, it stops the
  running profiles cleanly first. Profiles keep running when their client disconnects.

## Remote access

For web pages and for programs on other computers ([guide](../guides/remote-access.md),
[ADR 0014](../development/adr/0014-remote-access.md)). Settings (`remote_access`): `enabled`, `port` (a free one when
absent), `address` (one address of the computer) or `all_interfaces`, `origins`. `service.remote_access.status` tells
where the service listens, or why it does not.

- **Transport**: a WebSocket at `/`, one JSON message per text frame, at most 4 MiB; everything else is as on the local
  endpoint. `ws://` on a loopback address, `wss://` on any other, never the two on one port. The service sends a ping
  when it had nothing to send for 30 s and gives up a client that is silent for 75 s or takes nothing for 20 s.
- **Certificate**: self-signed, one per installation. Clients compare its SHA-256 with `listening.fingerprint`
  (`AB:CD:…`) before they send anything; its name and dates mean nothing.
- **Token**: `session.hello` must come within 10 s and carry it; there is one try per connection. A wrong or missing one
  is answered `unauthorized`, and 10 of them silence the address for 10 minutes. `service.remote_access.token` gives it
  to clients of the local endpoint, `replace_token` makes another and disconnects the clients of the old one.
- **Refused requests** (before a WebSocket exists): 403 for an `Origin` that is not in `origins`, 421 for a `Host` that
  is neither an address nor a name of this computer, 404 for another path. Programs send no `Origin`.
- **Close codes**: 1001 the service stops listening, 1008 no valid `session.hello` or the token was replaced, 1009 a
  message over the limit.
- **For programs on the service's computer only** — `not_supported` with the detail `local_only`, from a network client:

| Calls | Refused |
|---|---|
| `profiles.export`, `import`, `import_preview`, `element.upload`, `downloads.set_dir` | always: they take a path |
| `pages.screenshot`, `pages.pdf`, `element.screenshot`, `cookies.export`, `stream.start` | with a file target; leave `to` out |
| `input.drag`, `engines.install`, `extensions.install` | with `files`, with `dev_path`, with `path` (a package of the library is installed) |
| `pages.open`, `pages.navigate`, `profiles.create`, `profiles.update` | with an address that is not `http`, `https`, `data` or `about:blank` |
| `frames.open`, `automation.cdp.enable` | always: shared memory, an endpoint on 127.0.0.1 |
| `stream.start` | from another computer: the stream is served on 127.0.0.1 |
| `profiles.create`, `profiles.update` | with `automation.cdp` on |
| `service.shutdown`, `service.remote_access.token`, `replace_token` | always |
| `service.settings.set` | with another `remote_access` or `geoip_database` |

`session.hello` does not list the methods that are always refused.

## Session

The first request of a connection is `session.hello` `{client, versions, events, token?}`; anything else first fails
with `invalid_request`. `client` is `name/version` (`luzarix-browser-manager/0.3.0`): the name is recorded as the
**creator** of the profiles the client creates and as `by` in the events its calls cause. The result names the chosen
version, the service, the client's name, the methods the service implements and the events it can send. A connection
receives only the events it listed — exact names (`profile.state`) or a group (`page.*`).

## Envelope

JSON-RPC 2.0. A request is `{jsonrpc, id, request_id?, method, params?}`; `params` may be left out for a method that
takes none (`{}`). A response is `{jsonrpc, id, request_id?, result | error}`. An event is `{jsonrpc, method, params}`
without `id`.

`request_id` (optional, `[A-Za-z0-9._:-]{1,64}`) correlates one operation across the client, the service, the engine
and their logs; a retry with the same `request_id` is answered once (the service keeps the responses of the last 256
request ids for 10 minutes).

## Errors

`error` is `{code, message, data: {kind, retryable, detail?}}`. Clients branch on `data.kind`, never on `message`
(English, may change). `retryable` says whether the same request may succeed when sent again unchanged.

| Code | `kind` | Retryable | Meaning |
|---|---|---|---|
| -32700 | `parse_error` | no | The message is not valid JSON |
| -32600 | `invalid_request` | no | Not a valid request, or the first request is not `session.hello` |
| -32601 | `method_not_found` | no | No such method (`session.hello` lists the methods) |
| -32602 | `invalid_params` | no | Params do not match the method's schema or break a rule outside it (`detail`: the member) |
| -32603 | `internal_error` | no | A fault of the service; its log has the details |
| -32001 | `invalid_state` | no | The profile's state does not allow it: not running (its pages take no calls from the beginning of a stop on), running, or handed over |
| -32002 | `not_supported` | no | This service, engine or computer cannot do it (yet); detail `local_only`: not over the network |
| -32003 | `busy` | yes | Another operation holds the profile |
| -32004 | `not_found` | no | No such profile, page, element, proxy, engine, download or contact |
| -32005 | `engine_unavailable` | no | No engine can run the profile, or the engine stopped answering; detail `engine_withdrawn`: the only one there is was taken back |
| -32006 | `timeout` | yes | The operation did not finish in time |
| -32007 | `resource` | no | Not enough disk space, memory or handles; also a result above the message limit |
| -32008 | `incompatible` | no | API versions do not match, or the engine is older than the profile has used |
| -32009 | `conflict` | no | A name is taken, a revision is stale, or the object is in use (`detail` says by what) |
| -32010 | `force_required` | no | The profile was created by another client (`detail` names it): repeat with `force` |
| -32011 | `proxy_failed` | yes | The proxy cannot be reached or refused; the engine never falls back to a direct connection |
| -32012 | `validation_failed` | no | The validator found errors: repeat `profiles.start` with `confirm_errors` |
| -32013 | `transfer_rejected` | no | A transfer file failed its checks: decryption, signature, hashes, limits or paths |
| -32014 | `navigation_failed` | no | The page could not be loaded (`detail`: the network error) |
| -32015 | `not_actionable` | no | The element is hidden, covered, disabled or detached |
| -32016 | `unauthorized` | no | Remote access without a valid token; the connection ends |

## Profiles, pages, elements

- A **profile selector** (`profile`) is an id or an exact name; an id is matched first. Events carry ids.
- A **page** is a tab of a running profile (`p1`, …); methods that take `page` use the active page when it is left
  out.
- An **element** is `{"ref": "f0:n12"}` (a node reference from the page model, stable while its document lives) or
  `{"query": {...}}` (the first node a page-model query finds: `{"css": "…"}`, `{"xpath": "…"}`,
  `{"text": {"text": "…", "exact": false}}`, `{"role": {"role": "button", "name": "Sign in"}}`). Element actions are
  native input: the element is scrolled into view with the wheel, the pointer moves to it, the click is trusted. A
  query waits for its element, a reference to a node that is gone fails at once.
- **Ownership.** `profiles.update`, `profiles.delete`, `profiles.stop`, `profiles.kill` and `profiles.reclaim` on a
  profile whose creator is another client fail with `force_required` unless the call has `force: true`, and so do
  `folders.rename` and `folders.delete` of a folder with such a profile; the other client learns of it from the events
  (`by`). Starting, cloning, reading and page work need no `force`.
- `profiles.list` is paged (`after` / `limit`, 100 rows by default, 1000 at most; `next` continues): a user may have
  tens of thousands of profiles. Running profiles: `{"status": "running"}`.

## Methods (1.0)

Types are named in the schema; `{}` is the empty object. `profile` / `page` below are the selectors above.

| Group | Method | Params → result | Notes |
|---|---|---|---|
| `session` | `hello` | `HelloParams` → `HelloResult` | First on every connection |
| `service` | `info` | — → `ServiceStatus` | Version, OS, data folder, counts, engines, clients, the Widevine module and the translation models the engines get |
| | `settings.get`, `settings.set` | — / `{settings}` → `ServiceSettings` | Host mode, pool size, engine updates and how they reach the profiles (`engine_pace`), default engine, remote access, IP-check services, GeoIP database, idle exit, Widevine, translation models |
| | `remote_access.status` | — → `RemoteAccessStatus` | Where the service listens to the network and with which certificate, or why it does not; its clients |
| | `remote_access.token`, `remote_access.replace_token` | — → `{token}` | Local clients only; the first call makes the token, replacing it disconnects network clients |
| | `shutdown` | `{stop_profiles?}` → `{}` | `busy` while profiles run, unless `stop_profiles`: they stop as with `profiles.stop`, all at once, and the answer comes when they have (30 s at most); nothing starts meanwhile |
| `engines` | `list` | — → `EngineList` | Installed engines, newest first; for a release how many profiles it has reached and when it reaches all of them (`rollout`), or that it was withdrawn and why ([engines.md](engines.md#step-by-step)) |
| | `install` | `{version? \| dev_path?}` → `EngineInfo` | A signed release (latest by default) or a local development build as `dev`; `engine.install_progress` |
| | `install_state` | — → `EngineInstallState` | Where the installation stands, one state for all: `stage` (`idle`, `checking`, `downloading`, `unpacking`, `installed`, `failed`), version, bytes, `missing` while there is no engine at all, and why the last installation failed |
| | `cancel_install` | — → `{cancelled}` | Ends the download of the engine that is being installed; whoever waits for the installation gets `engine_unavailable` with the detail `cancelled`. `false` when no download runs: an engine that has arrived is installed |
| | `remove` | `{version, channel?}` → `{}` | `conflict` while profiles run on it |
| | `check_updates` | — → `EngineUpdates` | The newest release installed and the newest one published, withdrawn ones left out |
| `profiles` | `list` | `{status?, labels?, folder?, tags?, search?, after?, limit?}` → `ProfileList` | Summaries, paged |
| | `get` | `{profile}` → `ProfileInfo` | `profile.json` + `state.json` + run status, creator, engine, CDP URL; `continuity` of an imported profile after its first start |
| | `create` | `{meta, device?, locale?, network?, proxy_url?, behavior?, start?, automation?}` → `ProfileInfo` | `device`: `{"generate": {...}}` (default: like this computer) or `{"model": {...}}`; a fresh seed; `conflict` on a taken name. `network` with `{"tor": {"country"?}}` goes through Tor, `proxy_url` through a new proxy, not both |
| | `update` | `{profile, force?, if_revision?, meta?, device?, locale?, network?, noise?, behavior?, start?, automation?, diagnostics?, locks?}` → `ProfileInfo` | Each given section replaces the stored one; `device` / `noise` need the profile stopped; `locks`: fields fixed by hand (ADR 0009) |
| | `delete` | `{profile, force?}` → `{}` | A running profile is stopped first |
| | `clone` | `{profile, name, copy_data?, fresh_fingerprint?}` → `ProfileInfo` | Source stopped |
| | `export` | `{profiles, to, include?, protect, mode?, exclude_sites?}` → `ExportResult` | One encrypted, signed `.lbprofile` file ([`transfer.md`](transfer.md)); `protect`: `{"recipients": [...]}` or `{"password": "..."}`; `mode` `move` (default) or `copy`; stopped profiles only |
| | `export_preview` | `{profiles}` → `ExportPreview` | What an export would take: bytes on disk by part (every optional part counted) and by site; nothing is written |
| | `import_preview` | `{path, password?}` → `ImportPreview` | Sender (`own`: written on this computer), profiles, part and site sizes, warnings; nothing is written |
| | `import` | `{path, password?, on_conflict?, enable_extensions?}` → `ImportResult` | Updates the engine first when the file needs a newer one; atomic |
| | `reclaim` | `{profile, force?}` → `ProfileInfo` | A handed-over profile may start here again |
| | `start` | `{profile, window_mode?, engine?, confirm_errors?}` → `ProfileInfo` | Returns once `starting`; `profile.state` follows. While the computer has no engine yet, or the program is not connected to Tor, the start waits (`waiting_for`: `engine`, `tor`) and goes on by itself ([ADR 0024](../development/adr/0024-a-start-waits-for-its-engine.md)); `profiles.stop` ends the start at any point. The engine has 5 minutes to answer: its very first start on a slow disk can take more than one |
| | `stop` | `{profile, force?, timeout_ms?}` → `ProfileInfo` | Clean: cookies and storage flushed, session kept; killed after `timeout_ms` (30 s). A profile that is still starting ends at once |
| | `kill` | `{profile, force?}` → `ProfileInfo` | Immediate |
| | `check_leaks` | `{profile}` → `LeakReport` | Whether anything of a running profile goes past its route: connections, WebRTC, DNS (docs/reference/network.md) |
| | `change_exit` | `{profile, force?}` → `{exit}` | Another exit of the Tor network in the same country for a running profile; what is open ends. `not_supported` for a profile that does not go through Tor, `proxy_failed` when no other exit answered |
| `folders` | `list` | — → `FolderList` | Folders by name, with colour and number of profiles; empty ones too ([ADR 0023](../development/adr/0023-folders-are-kept-by-themselves.md)) |
| | `create` | `{name, color?}` → `FolderInfo` | `conflict` on a taken name; names are trimmed and compared without case. A folder a profile names in `meta.folder` exists without it |
| | `rename` | `{folder, name, force?}` → `FolderInfo` | With all its profiles, running ones too, in one call; `conflict` when another folder has the name |
| | `set_color` | `{folder, color?}` → `FolderInfo` | One of the colours of `meta.color`; none without `color` |
| | `delete` | `{folder, force?}` → `{profiles}` | The folder only: its profiles stay, in no folder |
| `fingerprint` | `generate` | `{os?, like_host?, country?, class?, proxy?, tor?, seed?, constraints?}` → `{device, noise, report}` | Deterministic for a given seed |
| | `validate` | `{device, locale?, network?, diagnostics?, exit_country?}` → `ValidationReport` | Score and findings |
| | `catalog.list` | `{kind?, os?}` → `CatalogList` | GPU, font and voice sets, the keyboards of `device.keyboard` |
| `transfer` | `identity` | — → `{recipient_code, key_fingerprint}` | This manager's recipient code `lbr1…` |
| | `contacts.list`, `contacts.add`, `contacts.remove` | — / `{name, recipient_code, trusted?}` / `{recipient_code}` | Known senders and recipients |
| `proxies` | `list` | `{tags?, search?, after?, limit?}` → `ProxyList` | Passwords are never returned |
| | `add`, `update` | `{url, name?, tags?, rotate_url?}` / `{proxy, ...}` → `ProxyInfo` | `url`: `protocol://[user:pass@]host:port` |
| | `delete` | `{proxy, detach?}` → `{}` | `conflict` while profiles use it, unless `detach` |
| | `check` | `{proxy? \| url?}` → `ProxyCheck` | Exit IP, country, city, latency, UDP, remote DNS, IPv6; a listed proxy keeps it as `last_check` |
| | `rotate` | `{proxy}` → `ProxyCheck` | Calls the proxy's `rotate_url` (a mobile proxy changes its IP), then checks it again |
| | `import` | `{text, default_protocol?, tags?}` → `{added, skipped}` | One proxy per line; `skipped` gives each rejected line's number and reason (not a proxy, already listed) |
| `tor` | `status` | — → `TorState` | The program's connection to the Tor network: `stage` (`off`, `connecting`, `ready`, `failed`), `percent`, and the `problem` that holds it up ([network.md](network.md#tor)) |
| | `countries` | — → `{as_of, countries: [{country, exits}]}` | Countries a profile can leave the Tor network in, those with the most exits first; from the list of the last connection, or the one that came with the program |
| `pages` | `list` | `{profile}` → `{pages}` | |
| | `open` | `{profile, url?, background?, wait?, timeout_ms?}` → `PageInfo` | |
| | `close`, `activate` | `{profile, page}` → `{}` / `PageInfo` | |
| | `navigate` | `{profile, page?, url, referrer?, wait?, timeout_ms?}` → `NavigationResult` | `wait`: `commit`, `dom_content_loaded`, `load` (default), `network_idle` (nothing loaded for 500 ms after `load`). Chrome holds the `load` of a tab in the background back until it is shown when an icon lies in another SVG file; while a call waits, the engine brings the styles of such a page up to date, and the call ends. `timeout`: it takes longer than `timeout_ms`; `navigation_failed`: with Chrome's error (`net::ERR_…`), or when the address is a download, which goes on. A server's own error page is a page, with its `status`. As after an address typed by a person, the active page has the keyboard; except for `commit`, a shown page has also drawn and takes clicks and keys |
| | `reload`, `back`, `forward` | `{profile, page?, wait?, ...}` → `NavigationResult` | `invalid_state` without an entry to go to |
| | `resize` | `{profile, page?, width, height}` → `WindowBounds` | Outer size, kept within the display |
| | `screenshot` | `{profile, page?, full_page?, clip?, format?, quality?, to?}` → `ImageResult` | From the window's own frames, of a tab in the background too. `full_page`: the whole document, drawn from what the page paints (frames of other sites included) without a resize or a scroll the page could notice; what the page loads only on scrolling is not there yet, and WebP ends at 16383 pixels |
| | `pdf` | `{profile, page?, landscape?, print_background?, scale?, paper_*?, to?}` → `BlobResult` | |
| `input` | `mouse`, `key`, `wheel`, `touch` | `{profile, page?, event, raw?}` → `{}` | Native, trusted input; a press is preceded by movement unless `raw` |
| | `text` | `{profile, page?, text, humanize?}` → `{}` | Key by key with natural rhythm, or one IME commit |
| | `move_to` | `{profile, page?, x, y, humanize?}` → `{}` | |
| | `schedule` | `{profile, page?, events: [{at_ms, event}]}` → `{played, duration_ms}` | Played by the engine itself, with exact timing |
| | `drag` | `{profile, page?, from, to, button?, files?, humanize?}` → `{}` | Also drops files |
| `clipboard` | `get`, `set` | `{profile}` / `{profile, content}` | What the profile's pages see: an offscreen profile has a clipboard of its own, a visible one uses the computer's |
| `tracer` | `snapshot` | `{profile, page?, scope?, root?, format?, marks?, max_nodes?}` → `{revision, model? \| text?, marks?}` | `scope`: `interactive`, `full`, `text`; `format` `text`: one line per actionable element, or the readable text (scope `text`); `marks`: also a WebP picture of the viewport, one pixel to a CSS pixel, with a box and the `ref` at each element that can be acted on and seen |
| | `at_point`, `query` | `{x, y}` / `{query, limit?}` → `{node?}` / `{nodes}` | Through every frame and shadow tree |
| | `diff` | `{profile, page?, since}` → `{revision, diff}` | Between the snapshot `since` names and the page now |
| | `watch`, `unwatch` | `{profile, page?, min_interval_ms?}` → `{watch}` / `{profile, watch}` → `{}` | `tracer.changed` events |
| `element` | `click`, `type`, `select`, `hover`, `focus`, `scroll_into_view`, `upload`, `screenshot` | `{profile, page?, element, ...}` | Native input; `not_actionable` when hidden, covered or disabled; `timeout_ms` waits for actionability (5 s). `type` writes after what the field holds, or `clear`s it first; `select` takes values or labels; `upload` clicks the input, or its label when the input is hidden; `screenshot` shows the part in view |
| `frames` | `open`, `close` | `{profile, page?, kind, max_fps?, max_size?}` → `FramesHandle` / `{profile, frames}` → `{}` | `kind`: `ring` (shared memory, `lfr/1` layout) or `texture` (D3D11 shared textures, `lfr` 1.1, [`frames.md`](frames.md)). A delivery ends with the connection that opened it |
| `stream` | `start`, `stop` | `{profile, page?, codec?, fps?, max_size?, to?}` → `{stream, url?}` / `{profile, stream}` → `{frames, bytes}` | Hardware H.264 to a loopback WebSocket (WebCodecs) or a file; HEVC and AV1 later ([`frames.md`](frames.md)) |
| `cookies` | `get`, `set`, `delete`, `import`, `export` | see schema | Running profile. Every attribute (partition, creation and access times); `set` counts the cookies stored (invalid ones are left out); import / export as JSON (`Cookie` objects; import also reads the exports of cookie extensions and automation tools: `expirationDate`, `httpOnly`, `sameSite`, `hostOnly`) or Netscape `cookies.txt` |
| `storage` | `clear` | `{profile, types, origins?}` → `{count}` | `count`: the kinds cleared; session storage goes with local storage; with `origins`, cookies, HTTP cache and history of their registrable domains |
| `downloads` | `list`, `set_dir`, `cancel` | `{profile}` / `{profile, path}` / `{profile, download}` | |
| `dialogs` | `answer` | `{profile, page?, accept, text?, username?, password?}` → `{}` | After `dialog.opened`; `text` for a prompt, `username` and `password` for a login; for a permission `accept` is Allow or Block, kept for the site as Chrome keeps it; for an `insecure_site` Continue or Go back: the profile remembers the site, so `pages.navigate` then loads it |
| `permissions` | `set` | `{profile, origin, name, state}` → `{}` | The origin's site setting, as the user changes it in Chrome's settings; `prompt` returns it to the browser's default |
| `network` | `log.subscribe` | `{profile, enabled, url_contains?}` → `{}` | `network.request` events of the profile's pages and workers: URL, method, status, timings — never bodies; ends with the connection |
| | `rules.set` | `{profile, rules}` → `{count}` | Block, or set request headers |
| `script` | `evaluate` | `{profile, page?, expression, world?, await_promise?, timeout_ms?}` → `{value, type, exception?}` | `world`: `isolated` (default) or `main` (visible to careful pages) |
| `automation` | `cdp.enable`, `cdp.disable` | `{profile}` → `{ws_url}` / `{}` | CDP for Playwright and Puppeteer: a WebSocket of the service on 127.0.0.1 with a secret in its path, for as long as the profile runs; leaves more traces than the native API ([`playwright.md`](../guides/playwright.md)) |
| `extensions` | `list` | `{profile}` → `{extensions}` | Id, name, version, on or off, pinned, icon, `in_every_chrome` (Google Chrome has it in every profile, so one without it stands out); the browser's own are not listed. Running or stopped profile, as every method of the group. Guide: [`extensions.md`](../guides/extensions.md) |
| | `install` | `{profile, path? \| package?, enable?, pin?, force?}` → `ExtensionInfo` | `path`: an unpacked folder, a `.crx` (signature checked) or a `.zip`; `package`: from the library. Installing a newer version updates; `conflict` for an older one |
| | `update` | `{profile, extension, enabled?, pinned?, force?}` → `ExtensionInfo` | On or off; button on the toolbar or in the menu |
| | `remove` | `{profile, extension, force?}` → `{}` | With its data; in a stopped profile at the next start, before any page opens |
| | `library.list`, `library.remove` | — → `{packages}` / `{package}` → `{}` | Packages installed before, kept once for every profile; profiles keep their copies |

## Events (1.0)

| Event | Payload | When |
|---|---|---|
| `profile.added`, `profile.updated` | `{profile: ProfileSummary, by?}` | Created, cloned, imported; changed |
| `profile.removed` | `{id, by?}` | Deleted |
| `profile.state` | `{id, status, waiting_for?, engine?, error?, by?}` | `starting`, `running`, `stopping`, `stopped`, `crashed`. A start ends in `running`, or in `crashed` or `stopped` with an `error`: `stopped` when its proxy does not answer or Tor cannot be reached ([network.md](network.md)), or its engine did not come ([engines.md](engines.md#starts-without-an-engine)), then nothing starts it again by itself |
| `profile.warning` | `{id, source, message_key, args?}` | Validator, network protection, engine |
| `profile.export_progress`, `profile.import_progress` | `{path, done_bytes, total_bytes?}` | During a transfer |
| `page.created` | `{profile, page: PageInfo}` | A tab opened (by a call, a link or a script) |
| `page.closed`, `page.navigated`, `page.loaded`, `page.title`, `page.cursor` | `{profile, page, ...}` | `cursor`: the CSS name of the cursor the page wants under the pointer (`url`: a picture of the page's own), told when it changes, for embedding applications that draw their own |
| `page.crashed` | `{profile, page}` | A tab lost its document: its process crashed, ran out of memory or was ended from outside. The tab stays open; `pages.reload` or `pages.navigate` brings it back |
| `dialog.opened` | `{profile, page, kind, message, default_text?, origin?, permissions?}` | Answer with `dialogs.answer`. `kind`: `alert`, `confirm`, `prompt`, `beforeunload`, `login` (the server `origin` asks for a name and a password; told again after a wrong one), `permission` (`origin` asks for `permissions`; unanswered it stays open, as with a person who ignores it), or `insecure_site`: Chrome asks before it loads the site `origin`, which has no HTTPS; the page is blank meanwhile, and the call that went there failed with `navigation_failed` |
| `download.started`, `download.progress`, `download.finished` | `{profile, download \| id, ...}` | |
| `extensions.changed` | `{profile, enabled}` | An extension was installed, removed, switched or pinned, by a call or by the user in the window; `enabled`: the ids that are on |
| `tracer.changed` | `{profile, page, watch, revision}` | Watched model changed |
| `frames.stats` | `{profile, frames, fps, dropped, latency_ms}` | Once a second per frame delivery |
| `proxy.health` | `{proxy, ok, latency_ms?, error?}` | A proxy in use stopped or started answering |
| `proxy.changed` | `{by?}` | Proxies were added, changed or removed, by themselves or with a profile; `proxies.list` has the list as it is now |
| `tor.state` | `TorState` | The connection to the Tor network began, moved on, stands, or was given up; the same as `tor.status` answers |
| `engine.update_available` | `{version, build}` | Update policy `notify`, once per release |
| `engine.withdrawn` | `{version, build, reason?}` | An installed release was taken back: no profile moves to it any more ([engines.md](engines.md#withdrawn-releases)); once per release |
| `engine.install_state` | `EngineInstallState` | The installation of an engine began, moved on (every MiB, four times a second while unpacking), ended or failed; the same as `engines.install_state` answers |
| `engine.install_progress` | `{version, done_bytes, total_bytes?}` | The download alone; kept for clients that knew it before `engine.install_state` |
| `folders.changed` | `{by?}` | A folder was created, renamed, coloured or deleted; `folders.list` has them as they are now |
| `network.request` | `{profile, page?, worker?: {kind, url}, url, method, status?, resource_type, started_at, duration_ms?, from_cache, error?}` | After `network.log.subscribe` |

## Tests

- `cargo test -p lb-api`: the checked-in schema equals the generated one; the method table holds every method of
  1.0 exactly once, each with typed params and result; schema names never collide; every message of the example
  sessions is valid, with params, results, errors and event payloads checked against the tables; malformed params
  and results are rejected.
