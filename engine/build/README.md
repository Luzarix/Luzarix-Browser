# Engine build

The engine is Chromium with ungoogled-chromium and the Luzarix patch series, built on a Windows PC with ~150 GB free
on an NTFS disk (one Chromium version at a time) and 32 GB of memory.

## The development loop

1. Once: `engine/build/windows/prerequisites.ps1` (ATL/MFC, Windows 11 SDK 10.0.28000, Debugging Tools; asks for
   administrator rights) and a work root in `engine/build/local.json`: `{"root": "X:/somewhere/chromium"}`.
2. First build: `powershell -NoProfile -File engine/build/dev.ps1 -KeepGoing -NoRun` — fetches the pinned sources,
   prepares the tree, configures `out/dev`, builds `chrome` (several hours the first time; resumable).
3. Edit `engine/src/luzarix/` or a patch of `engine/patches/`.
4. Run `engine/build/dev.ps1` again: only changed files are written, ninja rebuilds only what they touch, the result
   starts (`about:version`). Minutes, not hours.
5. Engine problems are found without rebuilding: log categories (`lbc/1` `host.log_level`), crash dumps with
   symbols (`symbols.py`), and `diagnostics.disabled_surfaces` of a profile.

## Scripts

| Script | What it does |
|---|---|
| `fetch.py` | Source tarball (SHA-256 checked, resumable), ungoogled-chromium and ungoogled-chromium-windows at the pinned commits, unpacking, the optimisation profile (PGO) of the same Chrome |
| `apply.py` | `--stage base` once per version: pruning, toolchain downloads, both ungoogled series, domain substitution, Rust toolchain; `--stage luzarix` on every change: the Luzarix series and `src/luzarix`, keeping modification times |
| `site_names.py` | The real names of sites in the files of `engine/patches/site-names.list`, last step of `apply.py --stage luzarix` |
| `configure.py` | `out/<config>/args.gn` (ungoogled flags + `gn_args/windows_x64_<config>.gn`), GN bootstrap, `gn gen`, bindgen and Crubit |
| `build.py`, `process_tree.py` | ninja; `--keep-going`, `--time-budget <minutes>` (resumable; compilers and the linker end with ninja, so the state can be packed), every run logged |
| `package.py` | Reproducible engine zip, symbols zip, release manifest (`docs/reference/engines.md`); a release signs it (`ci/release.py`) |
| `probe.py` | Starts a built engine headless on a page served from memory; prints the full version, what it drew, the WebGL renderer, `navigator.webdriver` |
| `fetch_artifact.py`, `symbols.py` | A released engine or its symbols, signature and hashes checked |
| `rebase.py` | Moving the series to another Chromium version: `next`, `sparse` rehearsal, `refresh` of the patches |
| `engine_checks.py` | Every engine check below in one run, with a summary table |
| `check_parts.py` | The checks shared among several runners (`engine_checks.py --part 1/3`) and summed up again (`--join`) |
| `lbc_host.py` | The service's side of `lbc/1` for checks: control channel, `host.hello`, calls, events, `contexts.open` params |
| `surfaces_check.py`, `continuity_check.py`, `leak_check.py` | Device model surfaces in every context; a profile moved to another data folder (its sites in `continuity_pages.py`); network leaks over a browsing session |
| `background_check.py`, `processes_check.py` | Chrome's own services ask for nothing; the numbers of a host's processes and what is told when one crashes |
| `script_check.py` | A script of the API on a page that forbids `eval` and watches itself: every kind of answer, and nothing noticed |
| `words_check.py` | What ungoogled-chromium takes out and a page can tell: addresses in messages, sound at once on the sites of Chrome's list, hyphenation, lasting storage for the sites of Chrome's own web apps, a sign-in through the browser, a masked name looked up for a page only; no masked sentence in `chrome.dll` |
| `own_pages_check.py` | The browser's own pages (`chrome://…`, all the engine names): each opens and the engine lives on; the pages that list profiles know the context's alone and offer neither a guest nor another profile |
| `names_check.py` | A page opened by its name behind an HTTP proxy and behind a SOCKS5 proxy with UDP: resolved at the proxy's far side |
| `local_gateway.py` | A route that leads only to test pages, under names and ports of their own, and writes down every name and address asked for |
| `dns_probe.py` | Asks a gateway's DNS endpoint beside the engine: whether it was slow, and which names the resolver itself fails for |
| `profile_report.py` | The surface report (`report.json`, `report.html`) of one profile ([`docs/reference/surfaces.md`](../../docs/reference/surfaces.md)) |

Pinned versions: `engine/CHROMIUM_VERSION`, `engine/UNGOOGLED_COMMIT`, `engine/UNGOOGLED_WINDOWS_COMMIT`. Tests:
`python -m pytest engine/tests/build` (part of `ci/check.ps1`).
