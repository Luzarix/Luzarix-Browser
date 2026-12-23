# Detection-site check

Runs one fresh profile of the engine through public fingerprint and detection sites, runs the same sites in Chrome for
Testing as a control, and writes a Markdown report of what differs. The reference is "a real Chrome of the same
version": every value the engine shows should be what Chrome for Testing shows on the same computer (apart from what the
profile claims on purpose, such as the time zone of its exit address).

Windows only (the hidden-desktop launcher and the named pipe of the service); Python 3.10 or newer; no packages to
install: the service is reached with the repository's own client library (`clients/python`), the control browser over a
small DevTools client in `devtools.py`.

## What it needs

| What | Option | Environment variable |
|---|---|---|
| The service executable (`lbd.exe`) | `--lbd` | `LB_DETECTION_LBD`, then `LB_LBD` |
| The engine's `chrome.exe` | `--engine-exe` | `LB_DETECTION_ENGINE_EXE` |
| Its version (default: the `<version>.manifest` next to it) | `--engine-version` | `LB_DETECTION_ENGINE_VERSION` |
| Chrome for Testing's `chrome.exe` | `--control-exe` | `LB_DETECTION_CONTROL_EXE` |
| Endpoint of the check's own service | `--pipe` | `LB_DETECTION_PIPE` (default `\\.\pipe\luzarix-detection-check`) |
| Data folder of that service | `--data-dir` | `LB_DETECTION_DATA_DIR` (default `%LOCALAPPDATA%\luzarix-detection-check`) |
| Output folder | `--out` | — |

The check starts **its own** service on its own endpoint and data folder. It drops every `LB_` variable of the shell
first and refuses to start when the endpoint is already taken, so it never talks to the service a person works with.
The data folder keeps what the service downloads (the Widevine module) between runs; the profile is created for the run
and deleted at its end.

## Run

```powershell
$env:LB_DETECTION_LBD = "<path>\lbd.exe"
$env:LB_DETECTION_ENGINE_EXE = "<engine folder>\chrome.exe"
$env:LB_DETECTION_CONTROL_EXE = "<Chrome for Testing folder>\chrome.exe"
python tools/detection/check.py all --out <folder> --hidden <folder>\check.log
```

(The same with options: `--lbd`, `--engine-exe`, `--control-exe`.)

- `all` runs the engine, then the control, then writes `<folder>/report.md` (also printed). `engine`, `control` and
  `report` do each part on its own; `sites` lists the sites with their settle times.
- `--sites creepjs,pixelscan` limits the run; `--settle-factor 0.5` shortens every wait; `--title "Package 123"` names the
  report; `--limit` caps the other differing values per side and site.
- **Hidden desktop.** Browsers must never appear on the screen or take the focus. The check refuses to run on the
  visible desktop; `--hidden <log>` starts the same command again on a hidden desktop with its output in `<log>` (the
  console stays silent; read the log). The launcher alone: `python tools/detection/quiet.py <log> <command...>`.
  `--allow-visible` overrides, for a machine where nobody is watching.
- **One run at a time.** The tool does not lock the computer. When several people or agents share it, take your own lock
  before a run and release it after: two engines at once make every timing and load-dependent value unreliable.

## What a run does

**Engine.** Starts the service, waits until `service.info.widevine` appears (a real Chrome always has the module),
creates one profile with the generator's defaults ("like this computer") or the `profiles.create` parameters of
`--profile <file>` (to try one value at a time), starts it in the given window mode
(`offscreen` by default), then for every site: `pages.navigate` (wait for `load`), the site's settle time (the sites
run their own tests and show the verdict late), `tracer.snapshot` with scope and format `text`; the page text is what a
person reads in the main document (no page script runs). Then it stops and deletes the profile and shuts the service down;
a failed site is recorded and the run goes on.

**Control.** Chrome for Testing with a fresh temporary profile folder, `--no-sandbox`, `--disable-field-trial-config`
(the testing config is not what any Google Chrome runs with) and `--enable-features` / `--disable-features` from the
engine's `launches.h` (the features Google's public seed launches to every Chrome of the version; written by
`engine/build/chrome_launches.py`, and the engine applies the same list). The same sites, the same settle times, then
`document.body.innerText` over DevTools.

## Output

```
<out>/engine/   <site>.txt  one line per text run          run.json  browser, widevine, profile summary, per-site status
                profile.json  the profile the service made   lbd.log
<out>/control/  <site>.txt  one line per line of innerText  run.json  browser, switches, per-site status
<out>/report.md
```

`run.json` is written after every site, so an interrupted run still says what it got.

## The report

A summary table (site, engine facts, what differs in the control, verdict) that can be pasted into a results table, then
details per site: the facts that differ side by side, facts neither page showed (a pattern that no longer matches), and
the other words one page has and the other lacks, each with the words before it. Timings, long numbers and clock times
are left out. Verdicts: `same`, `differs`, `no facts` (the site has no readable facts or none was found), `not compared`
(a page is missing or failed).

The facts are regular expressions over the whitespace-collapsed page text (`facts.py`); the two sources cut lines
differently, so nothing depends on line structure. When a site changes its page, a fact turns up as "not found on either
page": fix its expression there. To add a site, add it to `sites.py` (name, address, settle seconds) and its facts to
`facts.py`.

The sites are third-party pages reached with an ordinary browser, one visit each, with no automation of their widgets.
Detection services that must not be driven by a script are tested by hand in a visible window and are not in the list.

## Tests

```
python -m pytest tools/detection -q
```

The pure parts (page text, facts, comparison, report, switches, WebSocket framing, command line) are unit tested; the
runs themselves need a browser and the network and are exercised by hand.
