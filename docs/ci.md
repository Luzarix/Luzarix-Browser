# Builds and releases on GitHub

The engine (Chromium with the Luzarix series and component) is built, checked, signed and published by GitHub Actions
on free runners; nobody builds it by hand. This page says how the pipeline works and what to do once to switch it on.

## Workflows

| Workflow | When | What it does |
|---|---|---|
| `checks` | every push and pull request | `ci/check.ps1`: Rust service (rustfmt, clippy for Windows and macOS, tests), the engine component's C++ core, code rules, documents, tests of the build scripts, the three client libraries. No Chromium. |
| `engine-build` | every night, by hand, and from `chrome-watch` | Builds the engine (a chain of runs) and packages it; then calls `engine-release`. |
| `engine-release` | after every finished build; by hand to repeat it | Checks the package, signs it, publishes the release and the update channel. |
| `chrome-watch` | every six hours | Moves the engine to every new stable Chrome. |

## How a build runs

A GitHub job lives six hours at most and a Chromium build takes about a day on the four cores of a free runner, so a
build is a chain of runs of `engine-build`:

1. `plan` (a cheap Linux job) decides whether the run goes on: a started run waits while another build is running; the
   nightly run builds only when the engine's inputs (`engine/patches`, `engine/src`, the pins, the build arguments)
   differ from those of the newest release (`ci_plan.py`).
2. `stage` fetches the sources, applies the series, configures and builds with ninja for as long as the job may
   (`ci_stage.py`; 5 h 55 min minus 45 min to pack). The first run builds the files of our own code first (the compile
   gate, `touched.py`): a compile error of ours shows within hours, not after a day.
3. When time is up the whole tree (`D:\lb\<version>`: sources and build output) is packed into 2 GB zip volumes
   (`ci_state.py`, file times kept to the tick: ninja compares them), uploaded as the artifact `engine-state`, and
   `stage` starts the next run of `engine-build` with `resume_run` set. The next run downloads the state, deletes the
   artifact it restored, unpacks and goes on. The build root is always `D:\lb`: the build output holds absolute paths. A hosted Windows runner has about 25 GB free on
   `C:` but 220 GB on `D:` (measured with the workflow `runner-probe`), so the tree, the state volumes and the package all
   live on `D:`.
4. The run in which ninja finishes packages the engine (`package.py`: zip, symbols, profile file map, manifest) and
   keeps it as the artifact `engine-package`.
5. `engine-release` unpacks the package as a user gets it and runs the engine checks of the `ci` profile
   (`engine_checks.py --profile ci`): on a runner without a GPU, `surfaces` and `frame_textures` are run and reported
   but do not fail the run. When all pass it signs the manifest with the release key, creates the release
   `engine-<chromium version>-lb<build>` with the files, and puts it at the head of `channel.json` in the release
   `engine-channel` (`ci_release.py`).

If packaging itself fails, the finished tree is kept as `engine-state` too: after a fix, run `engine-build` with
`resume_run` and `sha` (the fixed commit) and it packages again without compiling. If the checks or the release fail,
run `engine-release` by hand with `package_run` (the build run) and `sha`; the package is kept 14 days.

A failed run opens an issue labelled `engine-build` with the link to the run; the job summary lists the first failed
build steps and their error lines. A paused chain can be continued by hand: run `engine-build` with `resume_run` set to
the run whose `engine-state` artifact is still there (artifacts are kept three days).

The build number `lbN` counts the releases of one Chromium version; a Chromium version never rebuilt is `lb1`.

## New Chrome versions

`chrome-watch` asks Chrome's release service for the newest stable version and looks for the same tag in
ungoogled-chromium and ungoogled-chromium-windows (`chrome_watch.py`). With both it:

1. moves the three pins (`engine/CHROMIUM_VERSION`, `UNGOOGLED_COMMIT`, `UNGOOGLED_WINDOWS_COMMIT`),
2. carries the series over onto the new sources without a full tree (`rebase.py sparse`, then `refresh` writes every
   patch again as an exact diff),
3. commits to the branch `engine/chromium-<version>` and starts `engine-build` on it with `release` and
   `merge_branch`; after the release the default branch is moved onto the branch.

When a patch does not carry over, the branch still carries the new pins, an issue labelled `engine-move` lists the failed
hunks, and the artifact `rebase` holds the base the patches were tried on. Resolve the patches on the branch (see
`engine/build/rebase.py`), push, and run `engine-build` on the branch with `release` and `merge_branch` on.

## Switching it on (once)

1. Make an empty public repository (no README, no licence: standard runners are free without a minute limit for public
   repositories) and a fine-grained access token limited to it: Contents, Workflows, Actions, Secrets, Variables and
   Issues, each read and write. The workflows ask for the permissions of the built-in `GITHUB_TOKEN` themselves:
   nothing else to set. Keep the token in a file that only `ci/with-env.ps1` reads (`GH_TOKEN=...` in a dotenv file
   outside the repository); run every `gh` and pushing `git` command through it:
   `powershell -NoProfile -File ci/with-env.ps1 -EnvFile <file> -Run 'gh run list'`. The first push is
   `python ci/publish.py --repository <owner/name>` (also through the wrapper).
2. Make the release key: a 32-byte Ed25519 seed in a file outside the repository, then `python
   engine/build/release_key.py --repository <owner/name> --from-file <file>` (through the wrapper). The seed goes into
   the secret `LB_RELEASE_SEED` and the public half into the variable `LB_RELEASE_PUBLIC_KEY`; the file stays as the
   backup in the secret store (`--generate --backup <new file>` makes a seed itself). Without the key the pipeline
   still builds and checks the engine and keeps the package as an artifact; it only does not publish.
3. Put the public key and the channel address into the service (`lb-engine-store/src/release_keys.rs`: `RELEASE_KEYS`
   and `RELEASE_CHANNEL_URL`; `release_key.py` prints both lines) and release the service. Every engine published
   afterwards reaches all installed services by itself.
4. Start the first build: run `engine-build` by hand. The nightly run and `chrome-watch` take over from there.

## Limits and what to expect

- A free standard Windows runner has 4 cores and 16 GB; a full build takes about a day (six to eight runs of the chain).
  A change to the engine's own code rebuilds only what it touches when the state of an earlier build is at hand; the
  nightly run rebuilds from a clean tree (state artifacts live three days).
- Everything that decides whether a build may be published is in the repository: the checks (`engine_checks.py`), the
  key check (`ci_release.py` refuses a secret that is not the key named by `LB_RELEASE_PUBLIC_KEY`), and the
  service's built-in list of release keys.
- The workflows cannot be run before the repository is on GitHub; `actionlint` and the unit tests of the scripts
  (`engine/tests/build`) are what runs locally.
