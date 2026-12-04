# Engine releases `lbe/1`

The service installs, updates and removes engine builds by itself (`engines.*`, [`api.md`](api.md)). Every release
is described by a signed manifest; the service trusts nothing that the release key did not sign.

- Schema: [`engines.schema.json`](engines.schema.json) — generated from the Rust crate `lb-formats`.
- Example: [`engines-manifest.json`](examples/engines-manifest.json).

## Version

| Version | Date | Change |
|---|---|---|
| 1.0 | 2026-12-04 | First version. |

## Versions of an engine

An engine is its Chromium version plus a Luzarix build number: `158.0.8127.107-lb1`. The claimed browser version of
every profile is the Chromium version of the engine that runs it. The product (service, manager, `lbctl`, client
libraries) has its own semver version; `min_service` names the oldest service that may install an engine.

## Manifest

| Member | Meaning |
|---|---|
| `format` | `"lbe/1"` |
| `version`, `build` | Chromium version and Luzarix build number |
| `released_at` | Release time |
| `min_service` | Oldest service version (semver) |
| `assets` | `name`, `kind` (`engine`, `symbols`, `file_map`), `os`, `arch`, `size`, `sha256`, `url` |
| `signature` | Ed25519 signature of the release key, over the canonical JSON without `signature` (as in [`transfer.md`](transfer.md)) |

The release key lives only in the project's secret store and in the release pipeline; its public half is built into
the service.

## Installation and updates

1. The service fetches the channel's list of manifests, checks each signature, and picks the newest engine for its
   OS and architecture that its own version may install.
2. It downloads the `engine` asset, checks size and SHA-256, and unpacks it next to the installed versions
   (`engines/<version>/`), never over them.
3. New starts use the new version; running profiles stay on theirs until they restart; the previous version is kept
   for a rollback.
4. A profile never runs on an engine older than the highest one it has used (`state.json`, `highest_engine`):
   sites must not see the browser get younger.
5. Automatic updates are on by default (`service.settings`: `engine_updates` `auto`, `notify` or `off`).

A local development build is installed as the channel `dev` (`engines.install {dev_path}`); it is never signed and
never offered to other users.

## Symbols

The `symbols` asset holds the debug symbols of a build. Crash dumps stay local; a developer fetches the matching
symbols for a dump (`engine/build/symbols.py`) and reads the stack locally.
