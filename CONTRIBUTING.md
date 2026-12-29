# Contributing

Bug reports, ideas and pull requests are welcome. For a larger change, open an issue first, so that the approach is
agreed before the work is done.

## Build

The service and the command line need [rustup](https://rustup.rs) and Visual Studio Build Tools with the Windows SDK:

```
cd service
cargo build --workspace
```

The manager needs Node 22 as well:

```
cd apps/manager
npm install
npm run app:try      # the manager with a test engine, separate from an installed Luzarix Browser
```

`CARGO_TARGET_DIR`, or `[build] target-dir` in an uncommitted `.cargo/config.toml`, sends the build output to another
drive. The packages of the Python scripts are listed in `engine/build/requirements.txt`.

The engine is built by GitHub Actions ([Builds and releases](docs/development/ci.md)). A local build with
`engine/build/dev.ps1` needs about 150 GB and is only for work on the engine itself.

## Checks

```
powershell -NoProfile -File ci/check.ps1
```

This runs what the workflow `checks` runs for every pull request: formatting, linting and the tests of all parts, the
rules of the code, the links in the documents, licences, and a scan for keys and personal data.

## Rules

- **Contract first.** A feature starts in the contract ([`docs/reference/`](docs/reference/), schemas generated from the
  Rust types), then becomes an `lbctl` command, then a part of the manager. A contract changes only with a new version
  and a decision record.
- **Decisions are recorded.** A change of the architecture gets a new record in
  [`docs/development/adr/`](docs/development/adr/README.md). The basic ones are in
  [0000](docs/development/adr/0000-principles.md).
- **Small modules.** One responsibility per file, up to 250 lines per file and 50 per function. Dependencies go down the
  ranks of `service/code-rules.toml`; `python ci/check_code_rules.py` checks this. Code for one operating system lives
  in `lb-platform` and in `win/` and `mac/` folders.
- **Plain names.** No `new`, `fast`, `fix`, `temp`, `v2`, `super`, `universal` or `hack` in the names of files, types
  and functions (the Rust constructor `fn new` is fine).
- **The fingerprint belongs to the engine.** Values come from the profile's device model. JavaScript is never injected
  into pages.
- **The network is closed by default.** The engine reaches the network only through the service's gateway.
- **A transfer loses nothing** that a site can see or that a session depends on.
- **`unsafe`** is allowed in the platform crates and in `lb-frames` and `lb-encoder`, with a `// SAFETY:` comment on
  every block.
- **Dependencies** are pinned. GPL and AGPL code is not accepted.
- **Language.** Code, comments, commit messages and documents are in English.
- **Nothing private.** No keys, tokens, personal data or paths of your computer.

## Commits

Describe what changes for the reader of the history. A change that people who use the program notice gets a short line under
"Unreleased" in [CHANGELOG.md](CHANGELOG.md). Contributions are accepted under the
[Developer Certificate of Origin](https://developercertificate.org/): sign off every commit with `git commit -s`. There
is no contributor licence agreement.
