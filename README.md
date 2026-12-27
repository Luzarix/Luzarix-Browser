# Luzarix Browser

> **Status: preview.** The first version, for Windows, is on the
> [releases page](https://github.com/Luzarix/Luzarix-Browser/releases). Try it, but keep nothing in it that you cannot
> lose.

An anti-detect browser with engine-level fingerprint emulation and a local API for automation and embedding.

![The manager: eight profiles with their proxies, two of them running](docs/pictures/profiles.png)

- **Engine** — a Chromium fork (based on ungoogled-chromium). Every fingerprint surface is produced by the engine itself
  from one coherent device model per profile: no JavaScript injection, the same values in every frame, worker and
  HTTP header.
- **Service `lbd`** — owns profiles, proxies and engine versions; the local API `lba/1` (JSON-RPC 2.0 over a named
  pipe on Windows, a Unix socket on macOS).
- **`lbctl`** — the command line; client libraries for Rust, Python, TypeScript and Go; an MCP server for AI agents.
- **Manager** — a desktop app (Tauri 2) to create, edit, start and share profiles.
- **For developers** — the window's frames (GPU texture, shared memory, video stream), input events, a structured
  page model ("tracer"), profile management — without CDP and without a visible window.
- **Profiles travel** — one small encrypted `.lbprofile` file carries a profile with everything a site recognises it
  by, for another user to import.

Platforms: Windows x64 first; macOS later.

![A new profile: every value of the fingerprint can be seen, changed and drawn again](docs/pictures/fingerprint.png)

Writing a program against it: [developer guides](docs/guides/README.md).
What the program connects to by itself: [privacy](docs/privacy.md). It has no telemetry and no accounts.

## Install

1. Download `luzarix-browser-<version>-windows-x86_64-setup.exe` from the newest "Luzarix Browser" release and run it.
   It needs no administrator rights.
2. Windows warns about an unknown publisher, because the installer has no Microsoft certificate yet: "More info", then
   "Run anyway" ([more about it](docs/installer.md#without-a-certificate)).
3. Open the manager and create a profile. The first start downloads the browser engine, about 210 MB.

Updates come by themselves; Settings has the choice. Removing the program leaves your profiles where they are.

## Layout

```
docs/       contracts (API, engine control, profile, page model, frames, transfer), ADRs, conflict register
engine/     the Chromium fork as a patch series and the luzarix component (Chromium sources are never committed)
service/    Rust workspace: lbd, lbctl, lb-mcp and their crates
apps/       the manager
clients/    client libraries and examples
tests/      cross-component tests
ci/         local checks and CI workflows
```

## Build (service)

Requirements on Windows: rustup (the toolchain in `service/rust-toolchain.toml` is installed automatically) and
Visual Studio Build Tools with the Windows SDK.

```
cd service
cargo build --workspace
```

All local checks: `powershell -NoProfile -File ci/check.ps1`.

## Licence

Apache-2.0 for this repository's code ([LICENSE](LICENSE)); patches to Chromium are BSD-3-Clause, Chromium's own
licence. Third-party notices: [NOTICE](NOTICE). The Luzarix name and logo are not licensed: see
[TRADEMARKS.md](TRADEMARKS.md).

Users are responsible for following the rules of the sites they visit and the laws that apply to them.
