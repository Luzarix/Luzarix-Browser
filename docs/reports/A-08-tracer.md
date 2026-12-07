# A-08 — Tracer on Chromium's page content extraction

| | |
|---|---|
| Question | Can the page model `lbt/1` be built from Chromium's own page content extraction — every frame, cross-origin ones included, shadow trees open and closed — with no script in the page's worlds and no DOM change, within p95 ≤ 50 ms for the interactive scope? |
| Method | Engine 158.0.8127.107 (dev build) with the prototype: browser `//luzarix/browser/tracer`, render-frame helper `//luzarix/renderer/tracer`, Blink patch `70-tracer/node-tree-info.patch`. `engine/build/tracer_check.py`: a local page (form, open and closed shadow trees, same-origin and cross-site iframes) with 20 models taken and once without the tracer; ten reference sites over this PC's network, 12 interactive models with selectors, 6 without, 1 `full`. Every model validated against `docs/tracer.schema.json`. |
| Date | 2026-12-07 |
| Verdict | **go** for the model, frames, shadow trees and invisibility; **timing to be confirmed on an official-configuration build**: the dev build measures ~7.5× slower than Chrome for Testing in Blink layout, so its times are no reference. Fallbacks for heavy pages below. |

## How it works

1. **Browser** (`snapshot.cc`): `optimization_guide::GetAIPageContent()` with the actionable-elements options — Chromium's
   Annotated Page Content (APC) of the main frame and every subframe, stitched across processes, as one proto with
   geometry, interaction info, roles, labels, form control data and each frame's document identifier.
2. **Frame helpers** (`frame_details.cc` → `luzarix.mojom.TracerAgent`, frame-associated): for the nodes APC reports in
   its frame, each render frame's helper reads in C++ what APC leaves out — tag, the lbt/1 attribute set, the kind of
   shadow tree (open / closed: `blink::GetShadowTreeKind`, new public API of the patch) and CSS / XPath selectors by
   the Workflow Builder tracer's rules (id, `data-testid`, `name`, `aria-label` — each checked unique with
   `querySelectorAll` — then the position path) — plus the frame's scroll state.
3. **Model** (`content_tree.cc`, `node_model.cc`, `node_state.cc`, `page_model.cc`): APC's proto is read in one
   adapter file; refs `f<frame>:n<DOM node id>`, roles from APC's accessibility role or the implicit ARIA role, names
   from APC's label, `<label for>`, `aria-label`, `alt`, `title`, text, placeholder; state, geometry (device → CSS
   pixels, viewport → page by the main frame's scroll), actions.

No script runs in any world and nothing is written to the DOM: APC is Blink C++ and the helpers use Blink's public
C++ API only.

## Results

**Local page** (20 models): 14 actionable nodes, 3 frames (one cross-site, in another renderer process), the open
shadow tree's button and the closed shadow tree's input, the same-origin frame's button and the cross-site frame's
link and search field; every node has unique selectors; schema valid; **3.4 ms median, 4.2 ms max** per model.
What the page saw — DOM mutation records, focus / blur / scroll / pointer / key / input / visibility / selection
events, its own global names, the focused element — is **identical with and without the tracer** (the two mutation
records are the page's own, at load).

**Reference sites** (all models schema valid, no failures, no redacted frames):

| Site | Interactive nodes | Frames (cross-origin) | Shadow (open) | Median ms: APC / helpers with selectors / build | Median helpers without selectors | p95 ms interactive / without selectors |
|---|---|---|---|---|---|---|
| en.wikipedia.org (article) | 1057 | 1 | 0 | 165 / 265 / 18 | 14 | 567 / 266 |
| github.com (repository) | 277 | 1 | 0 (10 in `full`) | 86 / 62 / 5 | 6 | 160 / 98 |
| bbc.com/news | 130 | 2 (1) | 0 | 37 / 22 / 2 | 3 | 67 / 60 |
| youtube.com | 26 | 1 | 0 | 50 / 40 / 1 | 1 | 1391 / 18 |
| reddit.com | 2 | 1 | 0 | 1 / 1 / 0 | 1 | 3 / 2 |
| amazon.com | 3 | 1 | 0 | 2 / 1 / 0 | 1 | 4 / 4 |
| booking.com | 183 | 2 (1) | 0 | 60 / 51 / 3 | 3 | 2926 / 35 |
| developer.mozilla.org (`<input>`) | 1864 | 28 (27) | 1046 | 436 / 71 / 31 | 31 | 6816 / 504 |
| w3schools.com (iframes) | 479 | 5 (1) | 0 | 1888 / 105 / 8 | 45 | 4018 / 3843 |
| microsoft.com | 137 | 1 | 25 | 130 / 40 / 3 | 27 | 6709 / 139 |

reddit.com and amazon.com served a fresh profile a reduced page (2–3 controls); the models are still complete for
what they show. `full` scope: 18–3484 nodes, schema valid.

**Where the time goes.** The first model after a page loads is the costly one (1.2–5.2 s on YouTube, Booking, MDN,
Microsoft: APC's first pass while the page still settles); later ones are far cheaper — the p95 column is mostly that
first model. Of the later ones APC itself takes most of the time on big pages, and selectors add up to 0.25 ms per
node (`querySelectorAll` per candidate). **The dev build is slow**: forced layout plus `getBoundingClientRect` of 4000
links takes 328–365 ms in this engine and 42–56 ms in Chrome for Testing 158 on the same PC (DCHECKs, no official
optimisation), and the owner's VMs kept the CPU at 93–100 %. Scaled by that factor, an official build would build the
Wikipedia model in about 28 ms without selectors and 64 ms with them; MDN (28 frames) in about 70 ms.

## Decisions for B5

- **Selectors within the budget.** `selectors` is optional per node in `lbt/1`: the engine computes them while the
  snapshot's time budget lasts, in document order, and leaves them out after that; `tracer.query` and element
  locators compute them for the nodes they return. A per-call switch would change `lba/1` (new minor version and an
  ADR) and is proposed only if the official-build measurement of WU-B5-01 needs it.
- **Budget and truncation.** A snapshot over its budget returns what it has with `truncated: true` (the contract's
  `root` narrows the next one); the helpers answer per frame, so a slow frame is cut, not the page.
- **Warm model.** After the first model, `tracer.diff` from mutations (WU-B5-03) keeps it current instead of new full
  extractions; the first model of a heavy page is taken once.
- **Official-configuration timing** in WU-B5-01 (and B9): the p95 ≤ 50 ms target is checked there; the fallback of
  plan §9 (own DOM and layout walk) stays unused unless that check fails.
- APC is Chromium's internal API: one adapter file reads its proto (`content_tree.cc`); the A-09 rebase rehearsal
  measures how often it moves.

## Found for later

- APC gives no attribute list, no shadow-tree kind and no selectors — the render-frame helper adds them; `<label
  for>` names come from APC's `label_for_dom_node_id`.
- APC marks clickability by handlers; controls and links are clickable by role in the model.
- A form control's text is its value: reported as `state.value` only (passwords `••••`).
- Chrome sends the frame-associated helper requests on the frame's own channel: a frame that goes away answers with
  nothing and the model simply lacks its details.
