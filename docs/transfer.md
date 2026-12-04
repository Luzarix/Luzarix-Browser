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
  [`../engine/profile-files.json`](../engine/profile-files.json).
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
- **zstd**: level 19, long-distance matching, multithreaded; a batch of profiles is one stream, so similar data of
  different profiles compresses together.
- **tar** (POSIX ustar / pax): regular files only, entries in this order:

```
manifest.json                        the manifest (below), signed
profiles/<id>/profile.json           lbp/1 (docs/profile.md)
profiles/<id>/state.json             lbp-state/1
profiles/<id>/key                    the profile's 32-byte data key
profiles/<id>/proxy.json             optional: the proxy with its password
profiles/<id>/data/...               "data" files of the file map (and "cache" files in an exact copy)
```

### Recipient code and template string

- **Recipient code** `lbr1…`: the manager's X25519 public transfer key in Bech32 with the human-readable part `lbr`
  (the same key as an age recipient `age1…`, re-encoded). It is shown in the manager as "My recipient code"
  (`transfer.identity`).
- **Fingerprint template** `lbm1:<base64url(zstd(json))>`: a [`FingerprintTemplate`](transfer.schema.json) — the
  device model, the noise seed and switches, locale and behaviour, without any site data. Pasted into another manager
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
| `data` | Cookies (all attributes, session cookies included), Local and Session Storage, IndexedDB, Cache Storage and service workers, OPFS and file systems, storage buckets, private state tokens, site settings and remembered Client Hints, HSTS, Alt-Svc, device-bound session keys, open tabs, preferences | always, byte for byte (SQLite compacted with `VACUUM INTO`, LevelDB compacted by the engine) |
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
3. Limits: at most 1000 profiles, 200 000 entries, 64 GiB unpacked, 8 GiB per entry, a compression ratio below 1:200
   per entry (bombs).
4. Paths: only `profiles/<id>/…` of profiles listed in the manifest; relative, `/`-separated; no `..`, no absolute
   paths, no drive letters, no links or devices; data paths must match a `data` (or `cache`) rule of the file map.
5. Every entry's size and SHA-256 equal the manifest's; no entry missing, none extra.
6. Extensions stay off until the user confirms them in the preview.
7. Unpacking goes to a temporary folder inside `profiles/` and is moved in by an atomic rename; on any error
   nothing remains.

The service exports **stopped** profiles only (a consistent snapshot: `contexts.flush`, `contexts.compact`,
`contexts.digest` first). At the recipient's first start a new digest is taken and compared: "moved completely" or
the exact list of differences (for example a proxy with another country).

## Size

Only `data` files travel (caches and local files are usually more than 90 % of a profile folder). Guide values: the
passport and state are a few kilobytes; a profile with cookies and data of several sites is hundreds of kilobytes to
a few megabytes.
