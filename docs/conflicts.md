# Conflict and risk register

Every risk the project knows of, what it would cost, the measure against it, the work unit that owns the measure and
the test that proves it. A release candidate needs every row green (`WU-B9-04`). A new risk gets a new row and a
test; a row is never deleted, only marked as closed with its evidence.

Owner and test: a work unit id (`WU-…`) of the implementation plan, and the path of the test once it exists.

| # | Risk | Cost | Measure | Owner | Test |
|---|---|---|---|---|---|
| 1 | Chrome ships every two weeks | an outdated version is a fingerprint | hooks + own component, automatic version pipeline, new version ≤ 7 days; a profile always claims its engine's version | WU-A-09, WU-B9-06 | release lag check of the version pipeline (WU-B9-06) |
| 2 | Chromium internals change (content extraction, capture, profile manager) | breakage | adapters in `src/luzarix/`, DOM walk fallback for the tracer | WU-A-09, WU-B5-01 | `engine/src/luzarix/test/` adapter tests (WU-B5-01) |
| 3 | Free CI builds are slow (a day or two) | slow releases | development only on the local build (a change → minutes); CI for releases only | WU-0-12 | rebuild-after-change measurement, stage 0 (WU-0-12) |
| 3a | No CI account yet; the build disk holds one Chromium version | no releases; no room for a second tree | development independent of CI; one version on the build disk, the old tree removed first | WU-0-12 | free-space check of `engine/build/dev.ps1` (WU-0-12) |
| 4 | No Mac yet (macOS last) | macOS untested | platform layer and capabilities from the start; acceptance on a Mac | WU-E-07 | G-mac acceptance (WU-E-07) |
| 5 | `offscreen` differs from `visible` | detection | parity check gates every engine version | WU-B4-01 | `tests/parity/` (WU-B4-01) |
| 6 | `pooled`: shared caches (GPU shaders, fonts), shared `Local State` | profiles linked | caches per profile; linking tests; `isolated` by default if a risk cannot be removed | WU-A-04, WU-B9-04 | `tests/linking/` (WU-B9-04) |
| 7 | A `pooled` host crashes | N profiles fall | limit N, restore tabs, `isolated` mode | WU-B1-07 | `tools/bench/failures.py` case `engine` (WU-B9-03) |
| 8 | New detection techniques | detection | surface register, nightly online checks, quick releases | WU-B9-05 | detection suite (WU-B9-05) |
| 9 | A profile of another OS is weaker | detection | validator score and honest warnings (`host.foreign_os`) | WU-B2-03 | `lb-validator` rule tests (WU-B2-03) |
| 10 | Proxy without UDP | QUIC / WebRTC behave unlike Chrome | `auto` modes as Chrome under policies (QUIC off, WebRTC `tcp_only`) | WU-B3-04, WU-B3-08 | `tests/leaks/` WebRTC and QUIC modes (WU-B3-09) |
| 11 | The gateway's loopback port is open to other programs | someone else uses the proxy | per-profile token as SOCKS5 user, random port, `127.0.0.1` only | WU-B3-03 | `tests/lb-test-proxies/tests/gateway.rs` (only a known token gets through; a failing upstream never becomes a direct connection) |
| 12 | Ports in use by other tools (CDP from 9222, emulator ADB 7100–7299, remote desktop 9333) | conflicts | the service picks ports; CDP only on request | WU-B1-07, WU-B7-07 | `tests/failures/` busy ports (WU-B9-03) |
| 13 | Antivirus, SmartScreen, Gatekeeper | the program does not start | documentation, submission for analysis, signing | WU-C-04 | release checklist (WU-C-02) |
| 14 | Licence contamination (AGPL, GPL, MPL code) | legal risk | licence rules, `cargo-deny`, check in every work unit with foreign code | WU-A-07, WU-B1-01 | `cargo-deny` step of `ci/check.ps1` (WU-B1-01) |
| 15 | Codecs, Widevine | detection or legal risk | proprietary codecs in the build; Widevine downloaded on demand by the service | WU-B2-13 | `engine/tests/surfaces/media/` (WU-B2-13) |
| 16 | Tens of thousands of profiles | slow interface | virtual table, paged API, indexes | WU-B1-03, WU-B6-02 | `benches/` profile list (WU-B9-02) |
| 17 | Data lost in a crash or an update | user data | atomic writes, previous `profile.json` kept, export | WU-B1-03 | `lb-store` atomic write tests (WU-B1-03) |
| 18 | Hosting rules, reputation | repository blocked | factual positioning | WU-C-01 | public tree review (WU-C-01) |
| 19 | Computers without a GPU (software rendering) | detectable | validator warning; cannot be hidden fully | WU-B2-03 | `lb-validator` rule tests (WU-B2-03) |
| 20 | Inaccurate GeoIP database | time zone and position disagree | several IP services, database updates, manual override | WU-B3-06 | `lb-geo` tests `places.rs`, `update.rs`; majority vote in `tests/lb-test-proxies/tests/exit_ip.rs` |
| 21 | Memory leaks in long runs | degradation | 24-hour gate, an owner for every resource | WU-B9-01 | long run (WU-B9-01) |
| 22 | An agent changes the architecture inside a work unit | code and plan drift apart | ADRs, contracts with generated schemas, work unit format, code rules | WU-0-01 | `ci/check_code_rules.py`, schema drift tests of the contract crates |
| 23 | Profiles of the current Workflow Builder engine | users lose profiles | migration tool; the old engine stays until the release candidate | WU-B8-07 | migration tests (WU-B8-07) |
| 24 | Public repository from the start | code visible before the product is ready | README "in development", releases only after the release candidate, no keys or private integration code | WU-C-01 | public tree review (WU-C-01) |
| 25 | CI limits change (6 h per job, cache, artifact retention) | releases stop | build scripts independent of CI; fallbacks | WU-0-09, WU-0-10 | `engine/tests/build/` (WU-0-09) |
| 26 | A transferred profile is used in two places at once | sites see one cookie jar from two IPs | "move" by default: the sender's copy is blocked until reclaimed | WU-B1-11 | `tests/lb-fake-engine/tests/transfer.rs` (move, reclaim), `continuity.rs` (copy keeps the sender) |
| 27 | A forged or harmful transfer file | intrusion, foreign code | signature, hashes, limits, file-map paths only, extensions off until confirmed | WU-B1-10 | `tests/transfer/harmful/` (WU-B1-10) |
| 28 | The recipient's engine is older than the sender's | sites see Chrome get younger | import updates the engine first | WU-B1-09, WU-B1-11 | `tests/lb-fake-engine/tests/engine_import.rs`; start refusal in `engine_updates.rs` |
| 29 | New profile files in a new Chromium | data lost or extra data sent | file map per engine version; test "no files outside the map" | WU-0-06, WU-B1-11 | `continuity.rs` (a working profile stays inside the map); `lb-transfer` unmapped files left out |
| 30 | Session cookies are deleted at exit | sign-in lost after a transfer | "continue where you left off" for every profile by default (`start.restore_session`) | WU-B2-06 | session continuity test (WU-B9-07) |
| 31 | Device-bound session keys in the sender's TPM | session revoked on another computer | keys kept in software, in the profile, under the profile key | WU-A-06, WU-B2-06 | session continuity test (WU-B9-07) |
| 32 | Secure Preferences are signed with a machine-bound key | settings reset, extensions disabled at the recipient | signature with the profile key | WU-A-04, WU-B2-06 | transfer continuity across machines (WU-B9-07) |
| 33 | The recipient has another proxy or country | re-verification or sign-out | proxy carried by default; resolved geo values pinned in `state.json`; warning at import | WU-0-02, WU-B1-11 | preview warnings `import.proxy_*`; `continuity.rs` (a new exit country is one difference) |
