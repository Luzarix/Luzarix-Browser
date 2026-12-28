# 0023 — Folders are kept by themselves

- Status: accepted
- Date: 2026-12-28

## Context

A folder was only a name in `meta.folder` of a profile. It appeared with its first profile and vanished with the last
one, an empty folder could not exist, renaming one meant an update of every profile in it by the client, and two
clients could write "Shops" and "shops" for the same thing.

Folders with ids that profiles point to were considered. They would change `lbp/1` and every client that writes
`meta.folder`, and an imported profile would have to bring its folder with it.

## Decision

The service keeps a list of folders (name, colour) in `folders.json` beside the profiles, and `meta.folder` stays the
name of the folder a profile is in.

- A name in `meta.folder` that is not in the list is added to it: creating, changing and importing a profile work as
  before. A folder that lost its last profile stays until somebody deletes it.
- Names are trimmed and compared without case. A profile that names an existing folder in another spelling gets the
  folder's own spelling.
- `folders.rename` changes the folder and all of its profiles, running ones too, in one call; `folders.delete` removes
  the folder and leaves its profiles without one. Profiles of another client need `force`, as in `profiles.update`.
- Clients hear `folders.changed` and ask for the list again; the changed profiles are told as `profile.updated`.

## Consequences

- Methods and an event are new, nothing else changes; clients find them in the method list of `session.hello`.
- When the file is lost or cannot be read, the folders come back from the profiles, without colours and without the
  empty ones.
- The order is alphabetical. An order of the user's own would be a further field of the list.
