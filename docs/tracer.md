# Page model `lbt/1`

The tracer reports what a page shows and what can be done on it — for programs and AI agents — without running
anything in the page's main world, without changing the DOM and without CDP. The engine builds the model from
Chromium's own page content extraction (structure, geometry, actionable elements, frames) in the browser process,
collecting every frame, cross-origin ones included; actions go through native input.

- Schema: [`tracer.schema.json`](tracer.schema.json) — generated from the Rust crate `lb-tracer-model`. The root is
  a page model; `$defs/ModelDiff` and `$defs/Query` describe diffs and queries.
  Regenerate (schema and text snapshots): `LB_WRITE_SCHEMAS=1 cargo test -p lb-tracer-model --test schema`.
- Examples: [`tracer-login-form.json`](examples/tracer-login-form.json) and its text form
  [`tracer-login-form.txt`](examples/tracer-login-form.txt);
  [`tracer-feed-with-iframes.json`](examples/tracer-feed-with-iframes.json) (cross-origin frames, shadow trees,
  a truncated model) and [`tracer-feed-with-iframes.txt`](examples/tracer-feed-with-iframes.txt);
  [`tracer-diff-login-error.json`](examples/tracer-diff-login-error.json).
- Used by `lba/1` (`tracer.*`, element locators — [`api.md`](api.md)).
- Engine side: Chromium's Annotated Page Content plus a C++ helper in every render frame (tag, attributes, shadow
  tree, selectors); spike report [`reports/A-08-tracer.md`](reports/A-08-tracer.md), checks
  `engine/build/tracer_check.py` and `engine/build/reading_check.py`.

## Version

| Version | Date | Change |
|---|---|---|
| 1.0 | 2026-12-04 | First version. |

A page model carries `"schema": "lbt/1"`. Readers reject unknown fields; a new field or value is a new version and an
ADR.

## Page

| Member | Meaning |
|---|---|
| `url`, `title` | Of the main frame |
| `revision` | Grows with every change of the model; `tracer.diff` continues from it |
| `viewport` | `width`, `height` (CSS pixels), `dpr` |
| `scroll` | `x`, `y` and the document's `width`, `height` |
| `frames` | Every frame in document order; `index` 0 is the main frame |
| `nodes` | Every node in document order, frame by frame |
| `truncated` | The model was cut at `max_nodes` or by the time budget; ask again with a `root` |

The scope of `tracer.snapshot` decides which nodes are present: `interactive` (actionable elements and their context
— the default), `full` (every element), `text` (readable text only: every text run a person could read, whole, without
tags, selectors or actions; a password is never one). Large documents are built in parts within a time budget on the
renderer's main thread.

## Frames

`index`, `parent` (absent for the main frame), `owner` (the `<iframe>` node in the parent frame), `url`, `origin`,
`cross_origin` (origin differs from the main frame's), `name`.

A frame that is just being replaced, or whose scripts never pause, holds nothing up: the model comes without its nodes
(after ten seconds at most for the second kind). When the page itself does not answer, the call fails with `timeout` and
can be repeated.

## Nodes

| Member | Meaning |
|---|---|
| `ref` | `f<frame>:n<node>`, stable while its document lives |
| `parent` | Parent node; absent for the root of a frame |
| `role` | ARIA role (`button`, `link`, `textbox`, …); `generic` for an element without one; `text` for a text run |
| `name` | Accessible name |
| `tag` | Lowercase tag name; absent for a text run |
| `text` | Own text, whitespace collapsed: whole in scope `text`, at most 1000 characters in the others |
| `attributes` | Only `id`, `name`, `type`, `href`, `src`, `alt`, `placeholder`, `title`, `for`, `role`, `data-testid`, `aria-*` |
| `state` | `value` (a password is never reported: `"••••"` when not empty), `checked` (`true` / `false` / `mixed`), `selected`, `expanded`, `disabled`, `focused`, `editable`, `readonly`, `required`, `invalid`; left out when nothing is set |
| `geometry` | `viewport` and `page` rectangles, `visible_ratio` (0–1), `occluded` (hit testing at the centre finds another element) |
| `actions` | `click`, `type`, `select`, `hover`, `focus`, `scroll`, `upload` |
| `shadow` | `open` or `closed`: the node lives in a shadow tree of that kind |
| `selectors` | `{kind: css \| xpath, value, unique}`, best first: unique before others, stable attributes (`id`, `data-testid`, `name`) before positions; relative to the frame's document and shadow root |

## Queries

A query is one of `{"css": "…"}`, `{"xpath": "…"}`, `{"text": {"text": "…", "exact": false}}` (text or accessible
name contains — or equals — the text, ignoring case and extra spaces), `{"role": {"role": "button", "name": "…"}}`.
Every frame and shadow tree (open and closed) is searched; results come in document order, frame by frame, at most
`limit` (100 when absent). A selector or expression that does not parse is `invalid_params`.

`tracer.at_point` gives the topmost element at a point of the viewport, through frames: Blink's own hit test order of
the whole page is part of what the model is built from. `occluded` and the place to press an element come from the same
order (`engine/build/elements_check.py`).

- `css` matches inside one tree, as `querySelectorAll` does there: a selector does not reach across a shadow root.
- `xpath` runs on each frame's document; XPath knows no shadow trees.
- `text` answers with the innermost nodes: an element is left out when only the text of a found descendant matches.

## Diffs

`{from, to, reset, url?, title?, frames_added, frames_removed, added, changed, removed}`: new and changed nodes in
full, removed ones by reference. `reset: true` means too many changes or a new document — take a new snapshot.

The service makes a diff itself: it takes a new snapshot and compares it with the one `since` names (it keeps the last
snapshots of a profile's pages; an older revision answers with `reset: true`). `tracer.watch` sends `tracer.changed`
with a new revision, at most once in `min_interval_ms`, when a frame's DOM, styles or scroll position changed. The
engine finds that out by comparing the counters Blink keeps for itself: no observer is registered in the page, nothing
runs in its world, and nothing there takes longer (`engine/build/watch_check.py`).

## Text form

One line per actionable element, for AI agents and logs. A pure function of the model: the same model always gives
the same text (the examples' `.txt` files are snapshot tests).

```text
page "Sign in — Example" https://example.com/login rev 7
f0:n5 textbox "Email" focused required value="ann@example.com"
f0:n7 textbox "Password" required invalid
f0:n8 checkbox "Remember me" unchecked
f0:n10 button "Sign in"
frame f1 https://video.example/embed/42 cross-origin
f1:n4 button "Play"
```

- First line: `page`, the quoted title, the URL, `rev` and the revision.
- A node line: reference, role, the quoted name (when not empty), then state words in a fixed order: `checked` /
  `unchecked` / `mixed`, `expanded` / `collapsed`, `selected`, `disabled`, `focused`, `readonly`, `required`,
  `invalid`, `value="…"`, and `offscreen` (nothing visible) or `covered` (occluded).
- Nodes of a frame other than the main one follow a `frame f<index> <url>[ cross-origin]` line; a frame without
  actionable nodes gets no line.
- Quoted text: whitespace collapsed to single spaces, `"` and `\` escaped, cut at 80 characters with `…`.
- A last line `truncated` when the model was cut.

### Readable text

With scope `text` the text form is what a person reads, line by line, uncut and without references:

```text
page "Sign in — Example" https://example.com/login rev 7
Welcome back
Forgot your password? Reset it.
frame f1 https://ads.example/slot cross-origin
Shoes for everyone
```

A sentence with a link or a bold word in it is several text runs; runs next to each other on the page (at least half
of the lower one's height in common, a gap no wider than a line is high) share a line. The first line, the frame lines
and `truncated` are those of the form above.
