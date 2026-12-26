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

## Real names of sites

ungoogled-chromium masks the addresses of Google, YouTube and others in 17 000 files. `site-names.list` names the files
that get their real names back after the series: messages of errors and reports, what Chrome does otherwise on these
sites, push messages, extensions, links and words for the person. `engine/build/site_names.py` turns
ungoogled-chromium's own rules around and stops the build when a file does not come back exactly. A file that holds an
address the browser calls by itself does not belong there. After a move to a new Chromium version the check `words`
names every sentence of the program that is still masked; a file that is gone stops `apply.py` with its name.

## Writing a patch

A new patch is a spec in `engine/patches/specs/<name>.py` (`PATCH`, `EDITS`: per upstream file exact, unique anchors and
their replacements); `python engine/build/anchored.py engine/patches/specs/<name>.py` writes the diff against the file's
state before Luzarix touched it, `--check` says whether the patch on disk still equals the spec. A move to another
Chromium version regenerates the patch exactly or names the anchor that moved. Older patches were written the same way
from throwaway scripts; `rebase.py refresh` keeps them exact.

## Moving to a new Chromium version

`python engine/build/rebase.py next` names the newest stable Chrome and ungoogled-chromium tag;
`python engine/build/rebase.py sparse --to <version> --out <folder>` rehearses the series on that version without a
second full tree (only the touched files, through the pinned ungoogled-chromium layer) and reports, per patch, whether
it applies, with offsets, fuzz and failed hunks; the base it used is kept in `<folder>/base` for resolving conflicts.

The full move, as done for 158 → 159 (WU-A-09):

1. Pins: `engine/CHROMIUM_VERSION`, `UNGOOGLED_COMMIT`, `UNGOOGLED_WINDOWS_COMMIT` (the commits of the new tags).
2. `rebase.py sparse --to <version> --out <folder>` with the new pins (the new ungoogled-chromium layer).
3. A conflicting patch is resolved against `<folder>/base` and saved at its own relative path under
   `<folder>/patches/` (for example `<folder>/patches/luzarix/20-fingerprint/identity/user-agent.patch`).
4. `rebase.py refresh --out <folder>` writes every patch again as an exact diff against the new base, so the series
   carries no offsets or fuzz into the next move; `sparse` again must show every hunk exact.
5. The old tree is deleted (the work root holds one version), then `dev.ps1 -KeepGoing -NoRun` builds the new one,
   then the engine checks.

Report: `docs/reports/A-09-rebase.md`.
