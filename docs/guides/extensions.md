# Extensions

A profile has its own extensions, as a Chrome profile has. They are installed through the API, or in the
profile itself from the Chrome Web Store. Contract:
[`docs/api.md`](../api.md), group `extensions`; decisions: [ADR 0013](../adr/0013-extensions-of-a-profile.md).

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
or deleted (limits: 256 MB packed, 512 MB unpacked, 10,000 files). A running profile has the extension at once, a stopped one from its next start, before any page opens.

The same extension for several profiles is installed once from the file and then from the library (`--package`).

The identifier is the one Chrome gives: that of the `.crx`, or that of the `key` in the manifest. An extension with
neither gets one that belongs to the profile and the extension's name: it stays the same with a newer version and tells
nothing about this computer or your other profiles.

## Switching, pinning, removing

`extensions.update` switches an extension (`--enabled`) and pins its button (`--pinned`); `extensions.remove` removes it.

What the user does in the profile's window counts just the same: the service hears of it (`extensions.changed`) and
keeps it for the next start.

## Chrome Web Store

`https://chromewebstore.google.com/` works in a profile that has a window: "Add to Chrome" downloads the extension
through the profile's own connection and installs it. A profile without a window has nobody to answer Chrome's question
before the installation; use `extensions.install` with a file there.

- Extensions are not updated by themselves. Install the newer version over the old one, from the store or with
  `extensions.install`; the extension keeps its data.
- Extensions of manifest version 2 work.

## What an extension and a page can see

An extension installed by any of these ways is an ordinary installed one: `chrome.management` says so, no developer mode
is on, and it has the APIs of Chrome's stable version. `chrome.system.cpu` and `chrome.system.memory` report the
processors and the memory of the profile's device; the name of the processor is that of this computer.

A page finds an extension only as it does in Chrome: by the files the extension shows to it
(`web_accessible_resources`) and by what the extension changes in the page. A set of rare extensions is a sign by itself:
the fewer a profile has, the less it stands out.

## Profiles from somebody else

The extensions in a profile file from another person arrive switched off. Look at the list, then switch on the ones you
trust, or import with `enable_extensions` when you know the sender.
