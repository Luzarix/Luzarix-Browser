# 0016 — The extension every Google Chrome has comes from the service

- Status: accepted
- Date: 2026-12-25

## Context

Google Chrome installs one extension into every new profile by itself: "Google Docs Offline"
(`ghbmnnjooekpmoecnnnilnnbdlolhkhi`). Its manifest opens one file, `page_embed_script.js`, to every site, so any page
can ask whether it is there, and at least one detection service does. Chromium has the code only in builds with
Google's branding (`preinstalled_extensions.cc`). A browser that says it is Google Chrome and lacks the extension is
told apart by one request, without any fingerprint. Found by asking genuine Chrome and the engine the same questions:
of about forty groups of answers this was the only one that set them apart.

Chromium's own way downloads the package again in every profile, after the first pages have opened, and gives up for
good when that download fails.

## Decision

The service gives the extension to a profile **before its first start**.

- The package comes from the Chrome Web Store through Google's update server, once for all profiles, a day between two
  checks, like Widevine ([`engines.md`](../../reference/engines.md)). It is never part of a release. Only a package whose
  signatures are valid, the store's among them, and whose key gives the extension's id is kept.
- It goes in by the way of [ADR 0013](0013-extensions-of-a-profile.md): laid into the profile's folder, installed by
  Chrome's installer before the first page opens, switched on, its button in the menu as in Chrome.
- From then on it is an ordinary extension of the profile: Chrome's own updater keeps it up to date through the
  profile's connection, and the user may switch it off or remove it. The service does not bring it back.
- A profile from a transfer file keeps it switched on without the recipient's word, but as the service's own copy: the
  sender's files and the data of the extension go. Every other extension waits for the confirmation as before.

There is no setting: a profile without the extension is made by removing it. `extensions.list` marks it
(`in_every_chrome`), and the manager says what a profile loses with it before it is removed or while it is off.

## Consequences

- A new installation without a way to Google makes profiles without the extension. The first start waits for the
  package 10 seconds at most, later ones do not wait after a failed try.
- The extension is code of Google's inside the profile. It is asked only by pages of `docs.google.com` and
  `drive.google.com`, exactly as in Chrome.
- Profiles that ran before this decision do not get it.
