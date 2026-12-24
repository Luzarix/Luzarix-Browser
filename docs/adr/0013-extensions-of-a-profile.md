# 0013 — Extensions of a profile: Chrome's own installer, one library, ids that tell nothing

- Status: accepted
- Date: 2026-12-23

## Context

`lba/1` 1.0 names `extensions.list`, `install` and `remove` for a stopped profile. Three questions were open: how an
extension gets into a profile so that neither a page nor the extension can tell it from one the user installed; where
its files live when several profiles have it; and what its id is when its manifest carries no key. The usual ways are
visible: `--load-extension` and an unpacked installation mark the extension as a developer's, and the id of an unpacked
one is a hash of its folder's path, the same for every profile of the computer.

## Decision

**Installation.** The engine installs through Chrome's `CrxInstaller`, from a folder the service laid into the profile's
own data folder. The result is an ordinary installed extension (`Extensions/<id>/<version>_0`, no developer mode, no
remark on `chrome://extensions`). `lbc/1` gets `extensions.list`, `install`, `update` and `remove` of its own; the
extension's manifest may ask for anything Chrome lets the user grant: calling the method is the user's consent.

**Library.** `<data>/extensions/<package>` keeps the files of every installed package once, named by a hash of its
files. A profile gets a copy, because Chrome's installer owns an extension's folder, and a profile has to stay whole
when it moves to another computer. `extensions.library.list` and `extensions.library.remove` show and forget packages;
`extensions.install` takes `path` (folder, `.crx`, `.zip`) or `package`.

**Checks.** A `.crx` is taken only in the CRX3 format with every signature valid and one of them of the key its id comes
from. Archives and folders have limits (files, unpacked size, path length); names that leave the folder, links and
programs (`.exe`, `.dll`, `.bat`, `.cmd`), which a transfer file could not carry, are refused.

**Id.** The key of the CRX, else the `key` of the manifest, as in Chrome. Without either, the service derives a key from
the profile's id and the extension's name. It has the form of a public key and nobody has its private half. The id is
therefore the same after an update in the same profile, differs between profiles, so that a page that sees it cannot
link two of them, and says nothing about the computer.

**State.** `start.extensions` of the profile is the list of extensions that are on. The engine applies it right after
the profile's data are loaded, before any extension code runs, and reports every later change, also one the user made
in the window, as `extensions.changed`; the service writes it back. Changes to a stopped profile wait in its data folder
(`Extension Packages`), travel with it, and reach the engine in `contexts.open` (`settings.extension_changes`).

**Several profiles.** One call is one profile. A client repeats the call with the `package` id; each profile then has
its own answer and error.

New in `lba/1`: `extensions.update` (`enabled`, `pinned`), the two library methods, the event `extensions.changed`,
`force`, `package` and `pin` of `extensions.install`, `pinned` and `icon` of `ExtensionInfo`.

## Consequences

- The contract changes are additive.
- An imported profile has its extensions installed and switched off until the recipient confirms them
  (`enable_extensions`, or `extensions.update` later): an empty `start.extensions` is enough for that.
- Extensions from the Chrome Web Store are updated by Chrome's own updater inside the engine, each profile for itself
  and through its own connection. The service asks the store nothing: a list of every profile's extensions from this
  computer's address would link the profiles. The package in the library stays as it was added.
- Other extensions (folders, archives, a `.crx` without the store's signature) stay at their version; installing a
  newer package updates them and keeps their data. The store is not asked about them.
- An extension without a key has another id in every profile. Another extension or a site that expects a fixed id needs
  the packed file of its author.
