# Profile transfer `lbx/1`

A profile moves to another user as one encrypted, signed file `.lbprofile`. The recipient adds it to their own
manager and works in "the same browser": the same fingerprint, the same sessions and site data, the same proxy, an
engine at least as new. Everything a site can see or binds a session to travels byte for byte; only what the browser
itself treats as disposable is left out.

- Schema: [`transfer.schema.json`](transfer.schema.json) — generated from the Rust crate `lb-formats`. The root is
  the manifest; `$defs/FileMap` is the profile file map; `$defs/FingerprintTemplate` the template payload.
  Regenerate: `LB_WRITE_SCHEMAS=1 cargo test -p lb-formats --test formats`.
- Examples: [`transfer-manifest-move.json`](examples/transfer-manifest-move.json),
  [`transfer-template.json`](examples/transfer-template.json); the file map of the current engine:
  [`profile-files.json`](../../engine/profile-files.json).
- API: `profiles.export`, `profiles.import_preview`, `profiles.import`, `profiles.reclaim`, `transfer.*`
  ([`api.md`](api.md)).

## Version

| Version | Date | Change |
|---|---|---|
| 1.0 | 2026-12-04 | First version. |

The manifest carries `"format": "lbx/1"`. A reader refuses another major version and unknown members.

## Container

```
.lbprofile = age( zstd( tar ) )
```

- **age** (v1): encryption of the whole stream with authentication (ChaCha20-Poly1305, 64 KiB chunks). Recipients:
  X25519 keys of the recipients' managers, or a passphrase (scrypt). Nothing is visible outside the encryption header:
  no profile name, proxy or site.
- **zstd**: long-distance matching (window 64 MiB); a batch of profiles is one stream, so similar data of different
  profiles compresses together. Level 19 for an archive up to 2 MiB, level 3 for a bigger one: site data is mostly
  compressed already, so a stronger level saves a few per cent and takes tens of times as long. Until there are builds
  on macOS itself, the macOS service writes the fast level (the same format); every reader uses a pure-Rust decoder
  (windows up to 128 MiB).
- **tar** (POSIX ustar / pax): regular files only, entries in this order:

```
manifest.json                        the manifest (below), signed
profiles/<id>/profile.json           lbp/1 (docs/reference/profile.md)
profiles/<id>/state.json             lbp-state/1
profiles/<id>/key                    the profile's 32-byte data key
profiles/<id>/proxy.json             optional: the proxy with its password
profiles/<id>/gpu-set.json           optional: the catalogue record of its graphics card (ADR 0017)
profiles/<id>/data/...               "data" files of the file map (and "cache" files in an exact copy)
```

### Recipient code and template string

- **Recipient code** `lbr1…`: the manager's X25519 public transfer key in Bech32 with the human-readable part `lbr`
  (the same key as an age recipient `age1…`, re-encoded). It is shown in the manager as "My recipient code"
  (`transfer.identity`). A manager has **one** transfer key: a random 32-byte Ed25519 seed in `secrets.bin`. It signs
  manifests, and its X25519 form (the Montgomery form of the Ed25519 public key; the secret is the Ed25519 scalar)
  receives files — so the signer of a file maps to a recipient code, and a contact (`contacts.json`, by recipient
  code) is recognised as the sender. The key fingerprint is the first 8 bytes of SHA-256 of the Ed25519 public key
  (`1a2b-3c4d-5e6f-7081`). Recipients are classic X25519 (age v1) for short codes; a post-quantum code would be a new
  code version.
- **Fingerprint template** `lbm1:<base64url(zstd(json))>`: a [`FingerprintTemplate`](transfer.schema.json) — the
  device model, the seed, locale and behaviour, without any site data. Pasted into another manager
  it creates "the same computer", clean, without sessions. A few kilobytes of text.

## Manifest

| Member | Meaning |
|---|---|
| `format` | `"lbx/1"` |
| `created_at`, `sender` | When; the sender's chosen name (optional) and service version |
| `mode` | `move` (default: the sender's copy is marked as handed over and does not start until reclaimed) or `copy` |
| `include` | Optional parts that were included: `history`, `passwords`, `proxy`, `extensions`, `caches` (exact copy) |
| `min_engine` | The highest engine version any of the profiles has used; an older engine at the recipient is updated first |
| `profiles` | `id`, `name`, `revision`, `highest_engine` of each profile |
| `contents` | Every entry after the manifest, in archive order: `path`, `size`, `sha256`, file `class`, transfer `part`, `site` |
| `digests` | The continuity digest of each profile ([`control.md`](control.md), `contexts.digest`) |
| `signature` | Ed25519 signature of the sender's transfer key |

**Signature.** `{algorithm: "ed25519", public_key, value}` (base64). The signed bytes are the manifest without
`signature`, serialised canonically (RFC 8785: UTF-8, members sorted, no insignificant whitespace). The recipient
shows who signed (key fingerprint; a known or trusted contact) and that nothing was changed.

## File map

`engine/profile-files.json` (`lbx-files/1`) is published with every engine version: rules (first match wins) that
put each file of a Chromium profile into a **class** and a transfer **part**. Globs are relative to the profile's
`user-data` folder (the browser profile is `Default/`); `*` matches within a name, `**` across folders.

| Class | Meaning | Transferred |
|---|---|---|
| `data` | Cookies (all attributes, session cookies included), Local and Session Storage, IndexedDB, Cache Storage and service workers, OPFS and file systems, storage buckets, private state tokens, site settings and remembered Client Hints, HSTS, Alt-Svc, device-bound session keys, open tabs, preferences | always, byte for byte (SQLite compacted with `VACUUM INTO`, LevelDB compacted by the engine; without what belongs to the sender's computer, below) |
| `cache` | HTTP, code and GPU caches, component data, browser-internal heuristics | only in an exact copy |
| `local` | Logs, locks, journals, crash dumps, metrics | never |

Parts: `passport`, `state`, `key`, `proxy`, `site_data`, `history`, `passwords`, `extensions`, `caches`, `local`. The
user may leave out optional parts and, with a warning that the sign-in will most likely be lost, single sites.

Every engine version is tested so that a working profile has **no file outside the map**: a new Chromium file must
be classified before the version ships, so nothing needed is lost and nothing extra leaves.

## Safety checks on import

A file from someone else's hands is checked before anything is written:

1. Decryption (recipient key or password) and the manifest's schema; another major version is refused.
2. The signature; an unknown sender is shown as such.
3. Limits: at most 1000 profiles, 200 000 entries, 64 GiB unpacked, 8 GiB per entry; all entries together at most
   200 times the file's size plus 1 MiB (bombs); a manifest at most 64 MiB, documents at most 4 MiB, the key exactly
   32 bytes.
4. Paths: only `profiles/<id>/…` of profiles listed in the manifest; relative, `/`-separated; no `..`, no absolute
   paths, no drive letters, no `\ : * ? " < > |` or control characters, no Windows device names (`CON`, `NUL`,
   `COM1`, …), no names ending in a dot or space, only regular files (no links or devices); data paths must match a
   `data` (or, in an exact copy, `cache`) rule of the file map with the same class and part; executables (`.exe`,
   `.dll`, `.bat`, `.cmd`) are refused.
5. Every entry's size and SHA-256 equal the manifest's; no entry missing, none extra.
6. Extensions stay off until the user confirms them in the preview (`enable_extensions`) or switches them on later
   (`extensions.update`): their files and data come along, and the engine switches them off before any of their code
   runs. "Google Docs Offline", which every Chrome has, stays on, but as the recipient's own copy from the Chrome Web
   Store: the sender's files and data of it are removed ([ADR
   0016](../development/adr/0016-the-extension-every-chrome-has.md)). Changes to extensions that waited for the sender's
   next start come along too and are checked when they are read.
7. Unpacking goes to a temporary folder inside `profiles/` (`.import-<uuid>`) and is moved in by an atomic rename;
   on any error nothing remains. The data key and the proxy never touch the disk unprotected: they go from memory
   into `secrets.bin`. Folders an interrupted export or import left behind are removed when the service starts.

The service exports **stopped** profiles only (a consistent snapshot: `contexts.flush`, `contexts.compact`,
`contexts.digest` first). At the recipient's first start a new digest is taken and compared: "moved completely" or
the exact list of differences (for example a proxy with another country).

## Export details

- A SQLite database with free pages or a non-empty write-ahead log is copied into a scratch folder with `VACUUM INTO`
  (every record kept, the log folded in); any other file — and a database without free pages — travels byte for byte,
  read where it lies: an export needs no room for a second copy of the profiles. The files are hashed for the manifest
  first; one that is different when the archive is written ends the export.
- What the files know of the sender's computer stays there: the folders for downloads and saved files and the last one
  used in a file dialog (they carry the name of the computer's user), the settings of the print preview (its printers),
  the quality of the networks it was connected to (their names). None of it is the profile's, and the engine fills in
  the recipient's own. Everything else of those files travels unchanged. Code: `lb-transfer` `machine_state.rs`.
- Files of `user-data` the file map does not know are left out and logged (`files outside the profile file map`);
  the engine version test keeps that list empty.
- `move` marks each exported profile as handed over (`state.json`, `transferred: {at, to}`, `to` = the contact name
  of a single recipient or its code); it does not start until `profiles.reclaim`.

## Import preview warnings

| Key | Arguments | When |
|---|---|---|
| `import.unknown_sender` | `fingerprint` | The signer is not a contact |
| `import.existing_not_older` | `revision` | The profile exists here with the same or a newer revision (`update` keeps it) |
| `import.extensions_need_confirmation` | `count` | The profile carries extensions (off until confirmed) |
| `import.engine_update` | `version` | The newest engine here is older than the file's `min_engine`: the import installs a newer one first |
| `import.proxy_not_included` | `country` | The profile uses a proxy the file does not carry (pinned exit country given) |
| `import.proxy_country_differs` | `file`, `here` | The profile exists here and exits in another country |

A file this computer wrote is recognised by its own key: the sender is `own`, `known` and `trusted`, and there is no
warning.

While a file is written, the profiles in it do not start and cannot be deleted or updated from another file (`busy`);
a move holds them until they are marked as handed over. Copies of one profile may be written at the same time.

`profiles.export_preview` gives the sizes before an export. A site is what a folder of the profile names (its
IndexedDB databases): `exclude_sites` leaves those out, the site's cookies still travel.

The manager shows `transfer.site_excluded` (argument `site`) next to every site the user leaves out of an export.

## Continuity differences

The digest is taken when a profile stops (`contexts.digest`, saved as `profiles/<id>/digest.json`) and travels in
`digests`. An import leaves `profiles/<id>/expected-digest.json` (the digest, the sender's proxy and pinned exit
country); the first start compares, writes `profiles/<id>/continuity.json` (`complete`, `differences`) and forgets
the expectation. `profiles.get` returns the result as `continuity`.

At the recipient's first start the service takes a new digest and compares it with the one in the file, together
with the network a site sees. A run that ended before that is compared with the digest its stop takes, and without any
digest the expectation stays for the next run. No difference: "moved completely". Otherwise a `profile.warning`
(source `engine`) per difference, with these message keys:

| Key | Arguments | Meaning |
|---|---|---|
| `transfer.difference.engine_older` | `before`, `after` | The engine is older than the sender's (never expected: starts are refused) |
| `transfer.difference.surface` | `group` | A signal group of the parity set differs (`navigator`, `screen`, `webgl`, …) |
| `transfer.difference.cookies` | `before`, `missing` | Cookies of the sender are gone; what has expired since, was renewed or added by the first pages is no difference |
| `transfer.difference.storage` | `origin` | An origin lost a kind of storage (Local Storage, IndexedDB) |
| `transfer.difference.site_settings` | — | Permissions or remembered Client Hints differ, or a site the sender's browser would reach over HTTPS or HTTP/3 at once (HSTS, Alt-Svc) is forgotten; what has expired since, or was learned anew, is no difference |
| `transfer.difference.catalog` | — | The catalogue sets of the model differ |
| `transfer.difference.proxy` | `before`, `after` | Another proxy (or none) |
| `transfer.difference.exit_country` | `before`, `after` | The same proxy now exits in another country |

## Size

Only `data` files travel (caches and local files are usually more than 90 % of a profile folder). Guide values: the
passport and state are a few kilobytes; a profile with cookies and data of several sites is hundreds of kilobytes to
a few megabytes.
