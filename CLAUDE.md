# Notes for contributors and coding agents — Luzarix Browser

Anti-detect browser: a Chromium fork with engine-level fingerprint emulation (`engine/`), the per-user service `lbd`
with the local API `lba/1`, the CLI `lbctl`, client libraries, an MCP server and the Tauri manager.

## Where things are

- `docs/` — contracts (API, engine control, profile, page model, frames, transfer), the ADRs in `docs/adr/`, the conflict
  register, and [`docs/ci.md`](docs/ci.md) (how the engine is built and released).
- `service/` — the Rust workspace (rank rules in `service/code-rules.toml`). `engine/` — the patch series, the C++
  component `engine/src/luzarix`, the build scripts and their tests. `clients/` — Python, Go and TypeScript libraries.
- All checks: `powershell -NoProfile -File ci/check.ps1`. Public hygiene: `python ci/scan_public.py [--history]`.

## Rules (ADR 0000)

- API first: contract + generated schema → `lbctl` command → manager UI. Contracts change only by a new version and an ADR.
- Do not reopen decisions of `docs/adr/`; a new architecture decision → new ADR.
- Code, comments, identifiers, UI strings and documents in English. Neutral names: never `fix`, `universal`, `fast`,
  `super`, `new`, `v2`, `temp`, `hack`.
- Small modules: one file — one responsibility, about 250 lines per file and 50 per function; dependencies only down the
  ranks of `service/code-rules.toml`; extension through traits and registries; OS checks only in `lb-platform` and
  `win/` / `mac/` folders.
- The fingerprint lives in the engine (no JavaScript injection); the network is closed by default (gateway only).
- Profile transfer is lossless for everything a site can see or binds a session to.
- `unsafe` only in the platform group and in `lb-frames` / `lb-encoder`, each block with `// SAFETY:`.
- No GPL / AGPL code; dependencies pinned; no keys or tokens in the repository (the release key is a repository secret).
- The repository is public: no links to internal documents, no personal data or paths of a computer, no code only for
  one product.

## Environment

- Rust build output: set `CARGO_TARGET_DIR`, or put `[build] target-dir` into `.cargo/config.toml` at the repository root
  (not committed). Python packages of the build scripts: `engine/build/requirements.txt`.
- The engine is built by GitHub Actions (`engine-build`, `chrome-watch`; see `docs/ci.md`); a local build with
  `engine/build/dev.ps1` needs a disk of about 150 GB and is only for developing the engine.
