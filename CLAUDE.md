# Notes for Claude Code — Luzarix Browser

Anti-detect browser: a Chromium fork with engine-level fingerprint emulation (`engine/`), the per-user service `lbd`
with the local API `lba/1`, the CLI `lbctl`, client libraries, an MCP server and the Tauri manager.

## Resume work — read in this order

The implementation memory lives in the Workflow Builder engine project, not here:

1. `an internal document` — where we are, next action, blockers.
2. `…/progress notes/stages/<current stage>.md` — work units of the stage.
3. Only the sections of `an internal document` that the stage file names. Do not read the whole plan.
4. `…/progress notes/facts.md` — only when environment facts matter.

At the end of every work unit and before stopping, update the progress files (rules: `…/progress notes/README.md`).
Before publishing, this file becomes a contributor guide without these internal paths.

## Rules (ADR 0000)

- API first: contract + generated schema → `lbctl` command → manager UI. Contracts change only by a new version and an ADR.
- Do not reopen decisions of the plan (§21) or of `docs/adr/`; a new architecture decision → new ADR.
- Code, comments, identifiers, UI strings and documents in English. Neutral names: never `fix`, `universal`, `fast`,
  `super`, `new`, `v2`, `temp`, `hack`.
- Small modules: one file — one responsibility, about 250 lines per file and 50 per function; dependencies only down the
  ranks of `service/code-rules.toml`; extension through traits and registries; OS checks only in `lb-platform` and
  `win/` / `mac/` folders.
- The fingerprint lives in the engine (no JavaScript injection); the network is closed by default (gateway only).
- Profile transfer is lossless for everything a site can see or binds a session to (plan §4.6).
- `unsafe` only in the platform group and in `lb-frames` / `lb-encoder`, each block with `// SAFETY:`.
- No GPL / AGPL code; dependencies pinned; keys only in the Secrets vault (`secrets_*` MCP tools).
- The repository will be public: no links to internal documents in public files, no personal data or machine paths, no
  code only for Luzarix (the Workflow Builder integration lives in the Workflow Builder repository).

## Environment

- `M:` is FAT32 (no symlinks, 4 GB file limit, little free space): sources only. Rust output goes to
  `a local folder` (`service/.cargo/config.toml`; C: has little room). The engine is built locally on drive H: only
  (`a local folder`, one version at a time; never on M:, C: or D:); CI builds releases only.
- All checks: `powershell -NoProfile -File ci/check.ps1`.
