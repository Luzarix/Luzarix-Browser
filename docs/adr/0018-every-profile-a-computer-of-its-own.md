# 0018 — Every profile is a computer of its own

- Status: accepted
- Date: 2026-12-27

## Context

Services that know a visitor again without cookies do not ask for equal fingerprints. They hold a visit against the ones
they have and join it to a visitor when enough of it is likely to be the same computer. Fingerprint's public demo, asked
on 2026-12-26 and 27 with a fresh profile each time, joined profiles that were different by every hash:

- eight profiles behind one address were four visitors, seven behind another also four;
- with one value of a model changed at a time, from one address, the visitor stayed the same with another graphics card,
  memory, screen, scale, theme, text rendering or more fonts, and with several of these at once; it became another one
  with another number of logical processors or other languages;
- a visitor first seen behind one address came back behind three others, with profiles that shared the card, the number
  of processors and the screen and had another theme.

No profile was called tampered with, and genuine Chrome is joined in the same way. So this is not a sign of the browser;
it is about how much two profiles have in common. The generator avoided profiles that look alike, but took a value for
different when any of seven were, the theme among them.

Noise after rendering would make every hash different. It is no answer: it is a sign of its own (ADR 0010), and the
hashes are not what joins the visits.

## Decision

- `Look` (`lb-profile-schema`) says what two devices have in common for such a service, `Twins` counts the profiles of
  the list that share it, in this order:
  1. `anywhere` — the same graphics card, number of logical processors and screen size;
  2. `at_one_address` — as many logical processors behind the same proxy, or both without one;
  3. `lookalikes` — all that is shown and drawn is the same, though the card is another.
- The generator draws models until one has no twins, 256 at most, and else takes the one with the fewest, by the order
  above. Every draw comes from the same statistics: nothing is changed in a model to make it differ, so a rare one is
  never made up.
- `fingerprint.generate` takes the `proxy` the profile will use, `fingerprint.validate` the `profile` the model belongs
  to. A model asked for with a seed, or like this computer, is given as it is.
- The validator names what is left: `device.one_of_a_kind` (`warning`) for twins from any address,
  `network.one_computer_an_address` (`info`) for those behind one.

## Consequences

- A computer of 6 logical processors gives a hundred profiles that differ in card, processors or screen, one of 16 two
  hundred and more (`lb-generator/tests/distinct_devices.rs`).
- A profile claims no more processors than the computer has (ADR 0015), so only a few profiles can differ behind
  one address: two or three on a small computer. Real households are like that, but a service can join the rest. The
  answer is a proxy for every profile, and the validator says so.
- What a service sees besides (history of the address, time of the visits, accounts) is not the fingerprint's to
  change.
- The rules follow what one service did on two days. When another weighs values differently, `Look` is the one place to
  change.
