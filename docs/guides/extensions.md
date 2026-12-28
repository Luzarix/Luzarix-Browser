# Extensions

A profile has its own extensions, as a Chrome profile has. They are installed through the API, or in the
profile itself from the Chrome Web Store. Contract:
[`docs/reference/api.md`](../reference/api.md), group `extensions`; decisions: [ADR
0013](../development/adr/0013-extensions-of-a-profile.md).

## Installing

The commands, with a small extension of [`examples/my-extension`](examples/my-extension/manifest.json):

<!-- example: examples/extensions.lbctl -->
```
lbctl profiles create Shop
lbctl profiles create Work
# Run in docs/guides/examples, where the folder my-extension is.
lbctl extensions install Shop my-extension --pin
lbctl extensions list Shop
# The packages installed from files before; take an id from the answer for <package>.
lbctl extensions library
lbctl extensions install Work --package <package>
# The identifier of this example's extension follows from the "key" in its manifest.
lbctl extensions update Shop oiaoopmjldnfioieclhajhimlcepkedi --enabled false
lbctl extensions update Shop oiaoopmjldnfioieclhajhimlcepkedi --pinned true
lbctl extensions remove Shop oiaoopmjldnfioieclhajhimlcepkedi
```

The source is a folder with a `manifest.json`, a `.crx` file or a `.zip` file with the same content. The service checks
the manifest, and of a `.crx` its signature, copies the files, and gives them to the profile, so the source may be moved
or deleted (limits: 256 MB packed, 512 MB unpacked, 10,000 files). A running profile has the extension at once, a
stopped one from its next start, before any page opens.

The same extension for several profiles is installed once from the file and then from the library (`--package`).

The identifier is the one Chrome gives: that of the `.crx`, or that of the `key` in the manifest. An extension with
neither gets one that belongs to the profile and the extension's name: it stays the same with a newer version and tells
nothing about this computer or your other profiles.

## Switching, pinning, removing

`extensions.update` switches an extension (`--enabled`) and pins its button (`--pinned`); `extensions.remove` removes
it.

What the user does in the profile's window counts just the same: the service hears of it (`extensions.changed`) and
keeps it for the next start.

## In the manager

Open the profile's editor and its "Extensions" tab. Every change here is made at once, "Save" is only for the other
tabs; it reaches a running profile immediately and a stopped one at its next start.

- **Add:** drop a folder, a `.crx` or a `.zip` file onto the window, choose a file or a folder, or take one from
  "Added before".
- **Each extension:** the pin shows or hides its button on the toolbar, the switch turns it on or off, and the bin
  removes it after a confirmation, together with what it stored in the profile.
- **Several profiles:** select them in the table and press "Add an extension" (the puzzle piece). The dialog closes when
  every selected profile has the extension, and stays open otherwise.

## Google Docs Offline

Every new profile has this extension from its first start, because every Google Chrome has it and sites can ask for it.
Leave it switched on: a profile without it can be told from an ordinary Chrome. It takes part in nothing but Google
Docs and Drive. If you do not want it, switch it off or remove it like any other; it does not come back.

## Chrome Web Store

`https://chromewebstore.google.com/` works in a profile that has a window: "Add to Chrome" downloads the extension
through the profile's own connection and installs it. A profile without a window cannot show Chrome's question before
the installation; use `extensions.install` with a file there.

- Extensions from the store are kept up to date by the profile itself, as in Chrome: at its start and every few hours
  while it runs, through its own connection. This also holds for a `.crx` file from the store that you installed with
  `extensions.install`.
- When a newer version asks for more permissions, Chrome switches the extension off. Agree in the profile's window, or
  switch it on again in the manager or with `extensions.update`: that accepts the permissions.
- Extensions of manifest version 2 work.

Your own extensions (a folder, a `.zip` file, a `.crx` file that is not from the store) stay at their version. Install
the newer one over the old one with `extensions.install`; the extension keeps its data. The store is not told about
them.

## What an extension and a page can see

An extension installed by any of these ways is an ordinary installed one: `chrome.management` says so, no developer mode
is on, and it has the APIs of Chrome's stable version. `chrome.system.cpu` and `chrome.system.memory` report the
processors and the memory of the profile's device; the name of the processor is that of this computer.

A page finds an extension only as it does in Chrome: by the files the extension shows to it
(`web_accessible_resources`) and by what the extension changes in the page. A set of rare extensions is a sign by
itself: the fewer a profile has, the less it stands out.

## Profiles from somebody else

The extensions in a profile file from another person arrive switched off. Look at the list, then switch on the ones you
trust, or import with `enable_extensions` when you know the sender.
