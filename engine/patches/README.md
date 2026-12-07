# Patch series

`series` lists the Luzarix patches in the order they are applied on top of ungoogled-chromium; each folder's
`README.md` names its patches and their hooks. `engine/build/apply.py` applies them to pristine copies of the touched
files, so a change rewrites only the files it touches. `ci/check.ps1` measures the footprint (patches, upstream
files, changed lines) on every run.

## Rules for hooks

1. A hook calls one function of `//luzarix` and falls back to Chromium's own value; the logic lives in the component,
   never in the patch.
2. Anchor a hook on lines that rarely move — a function's signature, a distinctive statement. Avoid editing inside
   long include lists and argument lists: two of the three conflicts of the 158 → 159 rehearsal (WU-A-09) were
   neighbouring `#include` lines, the third a changed neighbouring argument.
3. New API that the component needs from Blink or content goes into new files (`web_node_tree_info.h`), not into
   widely included headers: a widely included header rebuilds thousands of files and conflicts more often.
4. One patch per hook group and folder; a folder's README lists every hook it adds.

## Moving to a new Chromium version

`python engine/build/rebase.py next` names the newest stable Chrome and ungoogled-chromium tag;
`python engine/build/rebase.py sparse --to <version> --out <folder>` rehearses the series on that version without a
second full tree (only the touched files, through the pinned ungoogled-chromium layer) and reports, per patch, whether
it applies, with offsets, fuzz and failed hunks; the base it used is kept in `<folder>/base` for resolving conflicts.
The full move (new pins, `dev.ps1`, the engine checks) needs room for a second tree. Report of the first rehearsal:
`docs/reports/A-09-rebase.md`.
