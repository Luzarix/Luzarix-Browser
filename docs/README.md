# Documentation

## Using the program

| Document | Contents |
|---|---|
| [First steps](guides/first-steps.md) | Install, create a profile, add a proxy, move a profile, uninstall |
| [Portable copy](guides/portable.md) | The program without an installer, on a USB stick too |
| [Privacy](privacy.md) | Every connection the program makes by itself |
| [Changelog](../CHANGELOG.md) | What is new in each version |

## Using it from your own program

| Document | Contents |
|---|---|
| [Quick start](guides/quickstart.md) | Create a profile, start it, open and read a page |
| [Without the manager](guides/command-line.md) | The service and the command line in an archive, for your own product |
| [Guides](guides/README.md) | Profiles, proxies, input, reading pages, frames, transfer, extensions, Playwright, MCP |
| [API](reference/api.md) | Every method and event of the service, `lba/1` |

## Reference

| Document | Contents |
|---|---|
| [API](reference/api.md) | The service's API: transport, methods, events, errors |
| [Profile](reference/profile.md) | The profile file and its device model, `lbp/1` |
| [Fingerprint surfaces](reference/surfaces.md) | What a site can read, what the engine reports and how it is tested |
| [Network](reference/network.md) | The gateway, proxies, DNS, QUIC, WebRTC, leak tests |
| [Page model](reference/tracer.md) | How a page is read, `lbt/1` |
| [Frames](reference/frames.md) | Shared memory, GPU textures and the video stream |
| [Transfer](reference/transfer.md) | The `.lbprofile` file, `lbx/1` |
| [Engines](reference/engines.md) | Versions, updates, `updates.json` |
| [Engine control](reference/control.md) | The channel between the service and the engine, `lbc/1` |

The JSON Schemas beside these documents are generated from the Rust types; [`examples/`](reference/examples/) holds
documents and recorded sessions that the tests check against them.

## Development

| Document | Contents |
|---|---|
| [Contributing](../CONTRIBUTING.md) | Build, checks, rules of the code |
| [Builds and releases](development/ci.md) | How GitHub Actions builds and checks the engine and publishes a version |
| [Installer and archives](development/installer.md) | What people download, and the updates of the program |
| [Performance](development/performance.md) | Targets, benchmarks, load and failure tests |
| [Decisions](development/adr/README.md) | Architecture decision records |
| [Risk register](development/risks.md) | Known risks and the tests that cover them |
| [Reports](development/reports/) | Measurements: detection sites, release tests, studies of single techniques |
