# Builds and releases on GitHub

The engine (Chromium with the Luzarix series and component) and the installer are built, checked, signed and published by
GitHub Actions on free runners; nobody builds them by hand. This page says how a version comes out, how the pipeline
works, how it protects itself, and what to do once to switch it on.

## Workflows

| Workflow | When | What it does |
|---|---|---|
| `checks` | every push to `main`, every pull request, by hand on any branch | `ci/check.ps1`: Rust service (rustfmt, clippy for Windows and macOS, tests), the engine component's C++ core, code rules, documents, tests of the build scripts, the three client libraries. No Chromium. A failed run also keeps the contract schemas the code makes (artifact `contract-schemas`). |
| `release` | by hand; from `engine-check` for an engine that follows a new Chrome | Makes a version: builds the installer, signs, publishes ([below](#a-release)). |
| `engine-build` | every night, by hand, and from `chrome-watch` | Builds the engine (a chain of runs) and packages it; then calls `engine-check`. |
| `engine-check` | after every finished build; by hand to repeat it | Checks the package. An engine that passes can go into a release; one that is wanted at once is merged and released. |
| `fingerprint-check` | part of `engine-check`; by hand | Compares the engine's Chromium with the version profiles run on, and the engine with Google's Chrome ([below](#what-a-new-chrome-changes-for-a-page)). A finding without an answer holds the release. |
| `engine-withdraw` | by hand | Takes a released engine back: no profile moves to it any more. |
| `engine-supervisor` | every half hour and after every build run | Starts the next job of a chain that died on the way. |
| `chrome-watch` | every six hours | Moves the engine to every new stable Chrome as soon as most people have it. |
| `launch-watch` | every day | Opens an issue when Google has switched a feature for every Chrome that the engine does not carry yet. |
| `program-build` | part of `release`; a push that changes how the installer is made; by hand | Builds the installer and the archives of the program ([installer.md](installer.md)), asks Microsoft Defender about them, installs, unpacks, updates and removes them on the temporary machine, keeps them as the artifact `program`. |
| `manager-ui` | a push that changes the manager; by hand | Opens the manager's real windows on the machine's desktop with the fake engine and runs every script of `apps/manager/tests/ui/`; pictures of the screen in the artifact `manager-ui`. |
| `runner-probe` | by hand | Measures a runner image: drives, cores, memory. |

The disks named in the workflows (`D:\lb`) are those of the temporary Windows machine GitHub gives to a job, not of
anybody's computer: it is thrown away when the job ends.

## A release

A version is one release on GitHub: `v0.1.1` with the installer, the two archives, the engine package and its symbols when the version
brings another engine, and `updates.json`, which installed programs read
([ADR 0025](adr/0025-one-release-for-a-version.md)).

1. The lines under "Unreleased" in [`CHANGELOG.md`](../../CHANGELOG.md) say what is new, for the people who use it. They
   become the text of the release. Without a line there is no release.
2. When the version brings another engine: a run of `engine-build` or `engine-check` that passed, not older than 14 days,
   of a commit the default branch has.
3. Rehearse: the workflow `release` with `version` and, for another engine, `engine_run` (the number of that run). It
   does everything with a key of the moment, up to a draft that nobody else sees and that it deletes again.
4. `gh variable set LB_PUBLISH_RELEASES --body true`, the same run with `publish`, and the variable back to `false`.

The run settles the version and the changelog, builds and tries the installer and the archives, signs, looks at the files as an installed
program does, lays them on GitHub as a draft and compares them there. Only then the release is shown, as the latest one,
and the commit "Luzarix Browser 0.1.1" (version and changelog) goes into the default branch. A run that fails leaves
nothing; start it again.

The variable `LB_PUBLISH_RELEASES` is the switch. With any value but `true` nothing is signed with the release key and
nothing is published: engines are built, checked and kept for 14 days, and a branch moved to a new Chromium by
`chrome-watch` is still merged once the checks pass, as merging code is not a release.

An engine is taken back by `engine-withdraw`: it changes `updates.json` of the latest release, and the releases after it
carry the entry on.

## How a build runs

A GitHub job lives six hours at most and a Chromium build takes about a day on the four logical cores of a free runner,
so a build is a chain of runs of `engine-build`:

1. `plan` (a cheap Linux job) decides whether the run goes on: of two runs started together the older goes on; the
   nightly run builds a release, so it builds only while releases are published (`LB_PUBLISH_RELEASES`) and the engine's
   inputs (`engine/patches`, `engine/src`, `brand/engine`, the pins, the build arguments) differ from those of the newest one
   (`ci_plan.py`). A build from scratch drops the state of an unfinished chain.
   It also writes `chain.json` (what this chain is: commit, branch, options, number of the job) for the supervisor.
2. `stage` fetches the sources, applies the series, configures and builds with ninja for as long as the job may
   (`ci_stage.py`; 5 h 55 min minus 45 min to pack). The first run builds the files of our own code first (the compile
   gate, `touched.py`): a compile error of ours shows within hours, not after a day, and is printed into the log.
3. When time is up the whole tree (`D:\lb\<version>`: sources and build output) is packed into 2 GB zip volumes
   (`ci_state.py`, file times kept to the tick: ninja compares them), uploaded as the artifact `engine-state` (kept
   seven days), and `stage` starts the next run of `engine-build` with `resume_run` set. The next run downloads the
   state, unpacks it, checks that ninja still has about as many steps to run as were left (`ci_progress.py`: a restore
   that lost file times or paths would redo the earlier work, and the job stops at once instead of spending five hours),
   goes on, and deletes the artifact it restored. The build root is always `D:\lb`: the build output holds absolute
   paths. A hosted Windows runner has about 25 GB free on `C:` but 220 GB on `D:` (measured with `runner-probe`), so the
   tree, the state volumes and the package all live on `D:`.
4. The run in which ninja finishes packages the engine (`package.py`: zip, symbols, manifest), keeps it as the
   artifact `engine-package`, and keeps the finished tree as the build cache (below).
5. `engine-check` unpacks the package as a user gets it, compares it with Google's Chrome and runs the engine checks
   of the `ci` profile (`engine_checks.py --profile ci`), a third of them on each of three runners (`check_parts.py`),
   about a quarter of an hour in all: on a runner without a GPU, `frame_textures` is run and reported but does not fail
   the run. When all pass, it keeps a note of it (the artifact `engine-checked`), which a release asks for. For an
   engine that follows a new Chrome it merges the branch and starts `release` with the next patch version.

The build number `lbN` counts the released engines of one Chromium version; a Chromium version never rebuilt is `lb1`.

## Why a change does not cost a day: the build cache

When a build finishes, its tree is packed and kept as an artifact named after the pins it is good for
(`build-cache-<chromium>-<ungoogled>-<ungoogled-windows>`, 90 days; `ci_cache.py`). An artifact appears whole or not at
all, and the run that made it deletes the older ones. The next build with the same Chromium and ungoogled-chromium pins
starts from it: ninja rebuilds only what the changed patches and component files reach, which is minutes to an hour for
a change of our own code. A new Chromium version finds no usable cache, builds from scratch (about a day on a free
runner) and replaces the cache.

A build of under 30 minutes on the cache keeps the cache as it is (packing takes about 8 minutes); a longer one — the
cache has drifted far from the sources — packs a fresh one. Builds do not wait for each other's checks: a new build
starts as soon as the older one has packaged its engine and only `engine-check` of that package is still running
(`ci_plan.py`); two builds that would both compile never run together.

## What protects a chain

- **Verdicts.** A failed job writes a verdict (`ci_verdict.py`, the artifact `verdict`): a compile error of ours, a
  patch that does not apply, or a restore that lost the earlier work gives the same result every time (no repeat, an
  issue labelled `engine-build`); a download that broke, an upload that failed or a cut runner may pass on a repeat. The
  next engine that passes all checks closes these issues.
- **Supervisor.** Every job starts the next, but a job can die first; then the last state artifact is the only trace of
  a day of work. `engine-supervisor` finds such a chain and starts its next job from `chain.json` and the state
  (`ci_supervisor.py`). It leaves alone a chain stopped by a verdict, a run cancelled by hand, and a chain that has
  failed three times in a row (it opens an issue then: the state stays seven days). A later run ends a chain only if it
  built: a nightly run that found nothing to build succeeds after its plan alone and does not count.
- **Memory.** A hosted runner has 16 GB; the peaks of the build went beyond it and the runner was lost. Ninja runs one
  job per logical processor (not its default of two more), and each job adds a 32 GB page file on `D:` before it builds
  (`ci_pagefile.py`, a best effort: the build goes on without it).
- **Rehearsal.** `engine-build` with `smoke` runs two short jobs (15 minutes of ninja each) through the whole hand-over:
  pack, upload, download, unpack, check, go on. Run it after any change of the chain's scripts, before a day of
  building depends on them. Nothing is released.
- **Failures are readable.** The failed steps of ninja and their error lines are printed into the log of the step
  `Build` and kept with the whole ninja logs (the artifact `ninja-logs`).

If packaging itself fails, the finished tree is kept as `engine-state` too: after a fix, run `engine-build` with
`resume_run` and `sha` (the fixed commit) and it packages again without compiling. If the checks fail, run
`engine-check` by hand with `package_run` (the build run) and `sha`; the package is kept 14 days. A check that fails now
and then is repeated on the same package with `only=<its name>` and `times=<number>`: each of the three runners runs it
that often, and nothing else happens.

## New Chrome versions

`chrome-watch` asks Google's version history for the newest stable version that at least half of all installations have
(Google gives a new one to a few in a thousand first, and a profile that claims it then stands out) and looks for the
same tag in ungoogled-chromium and ungoogled-chromium-windows (`chrome_watch.py`). With both it:

1. moves the three pins (`engine/CHROMIUM_VERSION`, `UNGOOGLED_COMMIT`, `UNGOOGLED_WINDOWS_COMMIT`),
2. carries the series over onto the new sources without a full tree (`rebase.py sparse`, then `refresh` writes every
   patch again as an exact diff),
3. reads anew which features Google launched for every Chrome of the version (`chrome_launches.py`), and writes down
   what the new Chromium changes for a page, with a place for each answer (next section),
4. commits to the branch `engine/chromium-<version>` and starts `engine-build` on it with `release` and
   `merge_branch`; after the checks the branch is merged into the default branch, and the next patch version comes out
   with the line "Updated to Chromium ..." in its changelog.

When a patch does not carry over, the branch still carries the new pins, an issue labelled `engine-move` lists the
failed hunks, and the artifact `rebase` holds the base the patches were tried on. Resolve the patches on the branch (see
`engine/build/rebase.py`), push, and run `engine-build` on the branch with `release` and `merge_branch` on.

Google also switches features for every running Chrome **without a new version**. `launch-watch` looks once a day
whether the engine still carries what every Chrome of its version has (`launch_watch.py`), and opens an issue that says
how to follow: a new build of the same version, which the profiles of that version get at their next start.

## What a new Chrome changes for a page

An engine that follows Chrome by itself can mark every profile at once: when Chrome gives pages something new to look
at, or writes a value another way while the profile's stays as it was. No check of ours fails then, as each expects what
we know. So an engine is released only after two comparisons whose every finding has an answer
([ADR 0019](adr/0019-a-new-chrome-is-compared-before-it-reaches-profiles.md)):

- **The source** (`drift_sources.py`, a minute, no tree needed): the new Chromium against the version compared last. It
  reads Chromium's own lists of what pages can call, the dictionaries and switches those lists leave out, the files
  behind a profile's values (`engine/fingerprint/watched.json`), the functions our patches work in, the patches of
  ungoogled-chromium and Google's launches.
- **The behaviour** (`drift_check.py`, on the built engine): Google Chrome of the same version, the one people have, and
  the engine visit the same pages. The engine has a profile that claims to be Google Chrome on this Windows and leaves
  every other surface to Chrome's own value. It tells where the engine answers otherwise than Google Chrome. A second
  profile describes this very computer, made of Google Chrome's answers on it, with every surface in the engine's hands:
  where it answers otherwise, putting a profile's values in the computer's place leaves a trace. Chrome for
  Testing would not do here: it has no Google branding, so what only Google Chrome does (the built-in keys of sites,
  PlayReady) is missing there as it is in Chromium. For where Chrome's own answer changed at a place a profile's value
  stands in, Chrome for Testing of this version and of the one before visit the pages too: Google gives out no older
  Google Chrome. GitHub's computers have no graphics card, so WebGL is Windows' software renderer in both: how a real
  card draws is compared by the engine checks on a computer that has one. What is known and explained is in
  `engine/fingerprint/known.json`, with the values: another value is a finding again.
- **What nobody else asks** is seen only by a site itself. A page that sends something to a server and gets a verdict
  back (a licence server, for one) is not found by either comparison, so the detection sites are visited before a
  release too, in a visible window, with a new profile each time and Google Chrome beside it.

A finding has an id made of its content. The answer goes into `engine/fingerprint/answers/<version>.json`:

```json
{"id": "api:WebTransport:7e9fe95a59", "answer": "follows", "why": "Statistics of the page's own connection; nothing of the computer."}
```

`answer` is `no effect` (no page can tell), `follows` (Chrome's own code does it in the engine as well, and it shows
nothing of the computer) or `changed` (we had to do something; `commit` names it). Ask of each: does it show a page
something of the real computer? Does a value of the profile stand in the place that changed, and is it still written as
Chrome writes it? Does another surface now have to agree with it? Before a new major version goes out, the detection
sites are visited with new profiles, and the answers name the report.

Work goes on the branch of the move: `python engine/build/drift_sources.py --out <folder>` shows what is open
(`--record` after another change of the pins or launches, `--version <version>` looks ahead at a Chrome that is not out
yet). When the engine is built, `fingerprint-check` tells the rest. Add the answers, push, and run `engine-check` with
`package_run` (the build) and `sha` (the commit of the answers): the engine is not built again.

A release without any finding reaches all profiles in two days, any other in seven
([engines.md](../reference/engines.md)); the signed manifest says which. When an engine turns out to be recognisable all
the same, `engine-withdraw` stops it at once.

## Switching it on (once)

1. Make an empty public repository (no README, no licence: standard runners are free without a minute limit for public
   repositories) and a fine-grained access token limited to it: Contents, Workflows, Actions, Secrets, Variables and
   Issues, each read and write. The workflows ask for the permissions of the built-in `GITHUB_TOKEN` themselves:
   nothing else to set. Keep the token in a file that only `ci/with-env.ps1` reads (`GH_TOKEN=...` in a dotenv file
   outside the repository); run every `gh` and pushing `git` command through it:
   `powershell -NoProfile -File ci/with-env.ps1 -EnvFile <file> -Run 'gh run list'`. Before the first push, `python
   ci/scan_public.py --history` looks for what must not go public.
2. Make the release key: a 32-byte Ed25519 seed in a file outside the repository, then `python
   engine/build/release_key.py --repository <owner/name> --from-file <file>` (through the wrapper). The seed goes into
   the secret `LB_RELEASE_SEED` and the public half into the variable `LB_RELEASE_PUBLIC_KEY`; the file stays as the
   backup in the secret store (`--generate --backup <new file>` makes a seed itself). Without the key the pipeline
   still builds and checks the engine and keeps the package as an artifact; it only does not publish.
3. Put the public key and the address of `updates.json` into the service (`lb-engine-store/src/release_keys.rs`:
   `RELEASE_KEYS` and `RELEASE_CHANNEL_URL`; `release_key.py` prints both lines), and the update key into
   `ci/program_key.py` ([installer.md](installer.md)). The first release needs an engine (`engine_run`).
4. Start the rehearsal (`engine-build`, option `smoke`), then the first build: run `engine-build` by hand. The nightly
   run, the supervisor and `chrome-watch` take over from there.

## When an antivirus is wrong

`ci/virus_check.py` asks Microsoft Defender, with the signatures of the day, about every engine (`engine-check`) and
every installer with its programs (`program-build`). A file it takes for a virus is not released: Windows would delete
it from people's computers.

1. Look at what it names. A real finding (a changed file, a library with a history) is repaired.
2. A false alarm is reported by the maker of the file, as a software developer, at
   <https://www.microsoft.com/wdsi/filesubmission>. The answer takes some days and holds for these files only.
3. Repeat the workflow on the same package (`package_run`) when Microsoft has taken the alarm back.

Other antiviruses are not asked. When somebody reports one, its maker has a form of the same kind.

## Limits and what to expect

- A free standard Windows runner shows 2 cores / 4 logical processors and 16 GB (measured with `runner-probe`); a full
  build takes about a day (six to eight runs of the chain).
- Everything that decides whether a build may be published is in the repository: the checks (`engine_checks.py`), the
  key check (a secret that is not the key named by `LB_RELEASE_PUBLIC_KEY` is refused), what a release looks at before it
  is shown (`ci/release_files.py`), and the service's built-in list of release keys.
- What runs only on GitHub (the workflows) is checked locally with `actionlint` and the unit tests of the scripts
  (`engine/tests/build`, `ci/tests`).
