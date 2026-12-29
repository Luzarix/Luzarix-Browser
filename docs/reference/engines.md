# Engine releases `lbe/1`

The service installs, updates and removes engine builds by itself (`engines.*`, [`api.md`](api.md)). Every release
is described by a signed manifest; the service trusts nothing that the release key did not sign.

- Schema: [`engines.schema.json`](engines.schema.json) — generated from the Rust crate `lb-formats`.
- How releases are built, signed and published: [`ci.md`](../development/ci.md).
- Examples: [`engines-manifest.json`](examples/engines-manifest.json),
  [`updates.json`](examples/updates.json).

## Version

| Version | Date | Change |
|---|---|---|
| 1.0 | 2026-12-04 | First version; channel list `channel.json` with the addresses of the manifests. |
| 1.1 | 2026-12-28 | `updates.json` with the manifests themselves in place of `channel.json` ([ADR 0025](../development/adr/0025-one-release-for-a-version.md)). |

## Versions of an engine

An engine is its Chromium version plus a Luzarix build number: `158.0.8127.107-lb1`. The claimed browser version of
every profile is the Chromium version of the engine that runs it. The product (service, manager, `lbctl`, client
libraries) has its own semver version; `min_service` names the oldest service that may install an engine.

## Manifest

| Member | Meaning |
|---|---|
| `format` | `"lbe/1"` |
| `version`, `build` | Chromium version and Luzarix build number |
| `released_at` | When the release came out (not when it was built): its share of the profiles grows from then on |
| `pace` | How fast it reaches the profiles: `careful` (the default when missing) or `quick`; see [Step by step](#step-by-step) |
| `min_service` | Oldest service version (semver) |
| `assets` | `name`, `kind` (`engine`, `symbols`; `file_map` in the first release only), `os`, `arch`, `size`, `sha256`, `url` |
| `signature` | Ed25519 signature of the release key, over the canonical JSON without `signature` (as in [`transfer.md`](transfer.md)) |

The release key lives only in the project's secret store and in the release pipeline; its public half is built into
the service (`lb-engine-store/src/release_keys.rs`). The service checks signatures strictly (RFC 8032 with
`verify_strict`: no small-order keys, canonical `S`); the all-zero placeholder key of unsigned development manifests
is never a signer. A release no built-in key signed is refused.

## Channel

`updates.json` is the one document an installed program asks for newer versions: a file of the latest release at
`https://github.com/Luzarix/Luzarix-Browser/releases/latest/download/updates.json`. At its top it holds the update of the
program itself, as Tauri's updater reads it (`version`, `notes`, `pub_date`, `platforms`;
[installer.md](../development/installer.md)); the updater passes over the rest. The service reads the member `engine`:

| Member | Meaning |
|---|---|
| `format` | `"lbe/1"` |
| `manifests` | The signed manifests of the engines on offer. An engine that did not change with a version stays in the release it came with, and its manifest names it there |
| `withdrawn` | Optional: engines that were taken back, each `{version, build, reason?}`; the reason is one English sentence for the user |
| `source` | Optional, for the pipeline: what the newest engine was built from (`commit`, `inputs`) |

A service passes over members it does not know: installed services read documents that are written years later.

The document is not signed: every manifest carries its own signature, and a manifest that fails its check is skipped (its
engine and the reason are reported). At most 64 manifests are read; a document larger than 1 MiB is refused.
`LB_ENGINE_CHANNEL` names another address (a mirror on any HTTPS server); its manifests still need a built-in release
key. Downloads use the TLS of the OS (SChannel, Security.framework) with the system proxy settings: integrity comes from
the signed manifest, not from the connection.

## Installation and updates

1. The service reads `updates.json`, checks the signature of each manifest, and picks the newest engine for its
   OS and architecture that its own version may install.
2. It downloads the `engine` asset into `engines/.downloads/<name>.part` (never more bytes than the manifest's
   `size`), checks size and SHA-256, and unpacks it into a staging folder, which is renamed to
   `engines/release-<version>-lb<build>/` — next to the installed versions, never over them. Every archive entry must
   stay inside the folder (no `..`, no absolute names); at most 50 000 entries and 16 GiB.
   A computer without an engine starts with the newest release that has reached every profile, as all of its profiles
   run on the first one, and gets the newest after it. While no release has come that far, the newest is the first.
3. New starts use the new version once it has reached the profile ([Step by step](#step-by-step)); running profiles stay
   on theirs until they restart. A release stays installed as long as a profile may still need it: until a newer one has
   reached every profile. One more is always kept to go back to (`engines.remove` of the newest makes `latest` the
   previous one again). The others are removed after the next check or install, unless a running profile or the setting
   `default_engine` uses them. `engines.remove` answers `conflict` while profiles run on the engine.
4. A profile never runs on an engine release older than the highest one it has used (`state.json`,
   `highest_engine`): sites must not see the browser get younger. Such a start answers `incompatible`.
5. Automatic updates are on by default (`service.settings`: `engine_updates` `auto`, `notify` or `off`). The service
   asks the channel a minute after it starts and then every six hours — at once while the computer has no engine, and
   again after five minutes when that failed; `notify` sends `engine.update_available` once
   per release. A higher build of the installed version is an update too. Installs run one at a time and report
   `engine.install_state` (and the download as `engine.install_progress`). `engines.cancel_install` ends the download that runs now, whoever asked for it; nothing of
   it stays, and an update the service wants itself is tried again at its next check.

A local development build is installed as the channel `dev` (`engines.install {dev_path}`, `lbctl engines install
--dev-path out/Default`); it is never signed and never offered to other users. The service registers the build where
it was built (nothing is copied) and reads its version from the `<version>.manifest` file a Windows build writes next
to `chrome.exe`; removing it removes only the registration.

### Starts without an engine

A profile that is started before the first engine has arrived waits for it: `profiles.start` answers `starting` with
`waiting_for`: `engine`, the service fetches the engine if it does not do so already, and the profile opens by itself.
All waiting profiles share one installation. `profiles.stop` ends the wait of one profile and the installation goes on;
`engines.cancel_install` ends the installation, and every profile that waited is `stopped` with the reason, as after a
download that failed. A start fails at once with `engine_unavailable` when there is nothing to wait for: no release
channel, the `dev` engine, or a version that is not installed while no installation runs. When every engine that could
serve was withdrawn, it fails with the detail `engine_withdrawn`.

Why an installation failed is told by the detail of its error: `engine_download` (the channel or the file could not be
reached), `engine_damaged` (signature, size, checksum or archive are not right), `engine_storage` (it could not be
written), `engine_unpublished` (the channel has no such release for this computer and service), `cancelled`.

## Step by step

An engine that sites can recognise marks every profile that runs on it. So a release does not reach all profiles of a
computer at once ([ADR 0019](../development/adr/0019-a-new-chrome-is-compared-before-it-reaches-profiles.md)): a start
on `latest` gets it when the profile's turn has come. The share grows with the time since `released_at`:

| `pace` | first day | second day | until day 4 | until day 7 | then |
|---|---|---|---|---|---|
| `careful` | 5 % | 15 % | 40 % | 70 % | all |
| `quick` | 25 % | 60 % | all | all | all |

Every profile has a place in the order, 0 to 99: the first eight bytes of the SHA-256 of its id (16 bytes) and the
Chromium version (text), as a big-endian number, modulo 100. A release takes the profiles whose place is below its
share. The order is another one for the next version, so that the first profiles are not always the same.

Which release a start on `latest` gets (`lb-engine-store/src/rollout/`), the newest first:

1. One older than `highest_engine` of the profile never.
2. One that was [withdrawn](#withdrawn-releases) never, unless the profile ran on this version and there is no other.
3. The first one that has reached the profile: by its share, or because the profile ran on this Chromium version before.
   Another build of a version is therefore a repair, which the profiles of that version get at their next start.
4. When there is none, the oldest one that points 1 and 2 allow: a computer with a single engine starts every profile,
   and a profile leaves a withdrawn release at once.

A profile that got a release once keeps it, whatever the clock says. The computer's clock decides: a release from the
future (a slow clock) is one of the first day, and a clock that is ahead brings a release sooner. A release without a
release time (`install.json` of an older service) has reached everybody.

`service.settings` `engine_pace` is `step_by_step` or `at_once`: then every profile gets the newest release at its next
start, but never a withdrawn one. `profiles.start` with `engine` set to a version moves one profile by hand, and it
stays there. `engines.list` says for each release the share it has reached now (`rollout.percent`) and when it reaches
every profile (`rollout.everybody_at`).

## Withdrawn releases

A release that turns out to be recognisable is taken back by naming it in `withdrawn` of `updates.json`. The service
keeps that list on the disk (`engines/withdrawn.json`) after every reading of the channel, so that it counts without a
network too:

- No profile moves to the release any more, and it is not installed any more, not by hand either. An update passes over
  it.
- A profile that ran on it moves at its next start to a newer release or another build of the same version, before its
  turn: a release that is known to be bad is worse than one that is not proven yet. Without one it stays where it is, as
  a browser never gets younger. With automatic updates the next check installs what the channel has.
- A start that names the version (`engine`, or `default_engine` of the settings) still gets it.
- When it is installed, clients get `engine.withdrawn` once, and `engines.list` says it (`withdrawn`, with the reason).
- When it is the only engine that a profile could run on, the start fails with `engine_unavailable` (detail
  `engine_withdrawn`) until there is another one. The next check installs the newest release that was not withdrawn.

A release that is no longer named there counts again: an entry goes only when it was a mistake, for a computer may come
back after years. The list is not signed: whoever can change `updates.json` can hide a withdrawal or make one up, but
never bring an engine onto a computer that the release key did not sign. With `engine_updates` `off` the service does
not read the channel and does not learn of a withdrawal.

## Widevine

The engine is built with Widevine support, but Google's Widevine CDM is not part of a release: Google's license and
its VMP signature keep it out. The service fetches it on the user's computer, the way Chromium's
component updater does and other Chromium-based browsers do:

1. While `service.settings` `widevine` is on (the default), the service asks Google's component update server
   (`https://update.googleapis.com/service/update2/json`, update protocol 3.1) for the component
   `oimompecagnajdejgnnjijobebaeigek` under its own updater name `luzarix`, a minute after it starts (at once without a
   module) and then once a day (every hour while it has none). The first profile started on a new installation has it
   fetched at once and waits for it up to 20 seconds, so that a profile's first session does not differ from its later
   ones; after a failed try starts do not wait. The service makes the request, not a profile: no profile traffic is
   involved.
2. A newer package (CRX3) is checked against the SHA-256 the server names, unpacked safely and kept as
   `components/WidevineCdm/<version>/` of the data folder; the older version is removed.
3. Before a host starts, the service links the CDM into the host's own folder,
   `host-data/<profile>/WidevineCdm/<version>/` (a copy where links fail). The engine's Widevine component installer
   registers it from there at start — before the first page asks; the engine's own component updater never fetches
   anything.
4. With the setting off, hosts get no CDM, the downloaded one is removed, and pages see a browser without Widevine
   (`NotSupportedError`, as Chrome before its component arrives). A failed download leaves profiles without protected
   media; it never stops a start. `service.info` names the version the engines get (`widevine`).

Google's builds show the module the program that runs it (`VerifyCdmHost_0`), and so does the engine, with its own
files. Without that call the module's first message in any session is a whole licence request of 1.5 KB with its client
identification readable, where Chrome's is a request for the server's certificate of 2 bytes; a page needs no licence
server to see it, and iphey.com did (2026-12-25; a genuine Chrome with the call switched off behaves the same, one
without its signature files does not).

The licence request that follows the certificate says which program asks and whether Google has signed it (VMP); the
engine is not signed, and the signature is not imitated. A page gets that request once a video or audio element has
the keys and something to play ([ADR 0026](../development/adr/0026-a-licence-request-waits-for-media.md)): protected
media plays, and a page that only wants to know who visits it learns nothing. Without the signature some services may
refuse protected HD video, as to other Chromium-based browsers. If Google changes its terms or the way the component is fetched, a release turns the setting off by default.
`engine/build/widevine_check.py` checks the engine side (blocking).

**PlayReady.** Google Chrome on Windows 11 also offers PlayReady with hardware protection, and a browser that calls
itself Google Chrome, has Widevine and does not offer it is told apart. The engine answers as Chrome does on the
claimed computer (Windows 11, x86-64, a card Chrome uses for it) and makes the media keys itself. Windows' own
PlayReady is never started: its process reaches the internet past the profile's route, and its licence requests are
signed by keys of the computer, which would link the profiles of one computer. A licence request is therefore refused,
as on a computer whose protected decoder fails; Chrome's own rule then leaves PlayReady out on that site for 30 days,
and the site uses Widevine. `engine/build/protected_video_check.py` checks it (blocking).

## Google Docs Offline

Google Chrome has this extension in every profile, and any page can ask for a file of it ([ADR
0016](../development/adr/0016-the-extension-every-chrome-has.md)). The service asks the same update server for
`ghbmnnjooekpmoecnnnilnnbdlolhkhi`, a minute after it starts (at once without a package) and then once a day, checks the
signatures of the package (the Chrome Web Store's among them) and keeps it in `components/DefaultExtension/`. A profile
gets it before its first start; the first profile of a new installation waits for the download up to 10 seconds. After
that the profile's own updater keeps it up to date and the user may remove it
([`extensions.md`](../guides/extensions.md)).

## Lists every Chrome gets between its versions

Google keeps some of what Chrome decides by up to date without a new version of Chrome. Each list is a component that
Chrome fetches some minutes after its first start; a site can tell a browser that is said to have lived for weeks and
has none. The engine has no component updater, so the service asks the same update server for every list, at once when
one is missing and then once a day, keeps them in `components/<folder>/<version>/` and links the newest into a host's
folder before the host starts. No start waits for them. The table is `lb-engine-store` `chrome_lists.rs`.

| Folder | What it holds | How a site notices |
|---|---|---|
| `PKIMetadata` | the keys that belong to pinned sites, the logs a certificate must be in, Chrome's root certificates and their short names | a picture of a pinned site that offers another key loads; the names go out in a TLS handshake |
| `CertificateRevocation` | certificates that were taken back | a site with such a certificate opens |
| `TrustTokenKeyCommitments` | the keys of the sites that give out Private State Tokens | see below |
| `Crowd Deny` | the sites whose question about notifications stays quiet | the question is asked |
| `MEIPreload` | the sites whose videos may start with sound before the user was there (YouTube, for one) | its first video does not start |

The keys a build carries are enforced for ten weeks after they were made, the ones of the list for ten weeks after
Google's last change of it, as in Chrome (`30-network/key-pins.patch`). Before a release `engine/build/drift_check.py`
compares with Google Chrome which sites with a fault open (`engine/tests/drift/sites.js`).

**Private State Tokens.** A site can ask the browser for such a token (`fetch()` with `privateToken`), a proof for later
visits that it has trusted this browser once; Amazon gives them out (2026-12). Without the keys of such sites the
request is refused before anything is sent. The tokens themselves belong to the profile that got them, like cookies.

## Translation models

Chrome translates on the device (`Translator`): when a page first asks, its component updater downloads Google's
TranslateKit library and the language pack of the pair. The engine has no component updater, so the service does it, the
same way as for Widevine:

1. While `service.settings` `translation_models` is on (the default), the service keeps the library
   (`lbimbicckdokpoicboneldipejkhjgdg`, about 20 MB) and the packs profiles need: English with Spanish and with French
   always, and English with every language of every profile (its own list, else the one pinned from its exit). A pack
   has about 60 MB. Chrome's table of packs is `lb-engine-store` `translate_kit/packs.rs`. Google is asked directly, so
   a profile that goes through Tor does not count: the pack would tell where its exit is. It gets the packs there are.
2. The first check comes a minute after the start, then once a day; a profile that starts without a pack of its
   languages has it fetched at once. Packages are checked as Widevine's are and kept as
   `components/TranslateKit/lib/<version>/` and `components/TranslateKit/models/<pair>/<version>/`; a pack no profile
   needs any more is removed.
3. A host gets hard links to every installed pack in its own folder (`host-data/<profile>/TranslateKit/`) before it
   starts, and a running host gets packs that arrive later. Chrome's own installers register them when a page asks.
4. With the setting off, hosts get none and the downloaded files are removed; `Translator.create()` then waits for a
   download that never ends. A failed download never stops a start. `service.info` names what the engines get
   (`translation_models`).

## Symbols

The `symbols` asset holds the debug symbols of a build. Crash dumps stay local; a developer fetches the matching
symbols for a dump (`engine/build/symbols.py`) and reads the stack locally.
