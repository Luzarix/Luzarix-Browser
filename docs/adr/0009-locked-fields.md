# 0009 — Fields the user fixed in a profile are kept in the profile

- Status: accepted
- Date: 2026-12-17

## Context

A profile's device model is generated whole (`fingerprint.generate`), and the manager offers "Regenerate" for a new
one. Users want to set some values by hand — a screen size, a graphics card, a time zone — and have them survive a
later regeneration, while everything else stays generated (plan §11.2 item 3: every field of the Fingerprint tab is
"auto" or fixed). Nothing in `lbp/1` said which fields were set by hand: the choice lived only in an open window and
was lost with it, and a profile moved to another computer could not carry it.

## Decision

- `profile.json` (`lbp/1`) gets an optional `locks`: field paths of the profile (the validator's `FieldPath` form,
  `device.cpu.cores`, `device.screens[0]`, `locale.timezone`), at most 64, sorted, without duplicates. A path fixes the
  field and everything under it.
- `profiles.update` (`lba/1`) gets an optional `locks` section that replaces the stored list whole, like every
  other section. `profiles.get` returns it as part of the profile.
- Only tools that generate a model again read the list: the manager's "Regenerate" asks `fingerprint.generate` for
  a new model (its `constraints` carry the fixed values it supports) and puts every fixed field back before it shows
  and validates the result. The service, the validator and the engine do not interpret `locks`; the model the engine
  gets is the same with or without them.
- The list travels with the profile (transfer files carry `profile.json` as it is) and is not part of the continuity
  digest: it changes nothing a site can see.

## Consequences

- The contract change is additive: profiles without `locks` read as before.
- A later service-side regeneration (`profiles.regenerate`, if it comes) honours the same list.
- A path that no longer names a field (after a schema change) fixes nothing; the manager drops it at the next save.
