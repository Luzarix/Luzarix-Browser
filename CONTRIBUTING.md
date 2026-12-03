# Contributing

Thank you for helping. Before you start, read [docs/adr/0000-principles.md](docs/adr/0000-principles.md).

## Rules

- **API first.** A feature is a contract first (`docs/`, schema generated from the Rust types), then an `lbctl`
  command, then the manager's UI.
- **Contracts change only by a new version and an ADR** (`docs/adr/`).
- **Small modules.** One file — one responsibility; about 250 lines per file and 50 lines per function at most;
  dependencies only go down the ranks in `service/code-rules.toml`. `python ci/check_code_rules.py` checks it.
- **Neutral names.** Never `fix`, `universal`, `fast`, `super`, `new`, `v2`, `temp`, `hack` in names of files, types
  or functions (the Rust constructor `fn new` is fine).
- **The fingerprint lives in the engine.** No JavaScript injection or wrappers; values come from the profile's device
  model.
- **The network is closed by default.** The engine reaches the network only through the service's gateway.
- Code, comments and documents in English.

## Checks

```
powershell -NoProfile -File ci/check.ps1
```

## Sign-off

Contributions are accepted under the Developer Certificate of Origin (https://developercertificate.org/): add a
`Signed-off-by: Name <email>` line to every commit (`git commit -s`). There is no CLA.
