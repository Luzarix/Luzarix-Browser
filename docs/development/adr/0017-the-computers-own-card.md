# 0017 — The service reads the computer's own graphics card

- Status: accepted
- Date: 2026-12-26

## Context

A page sees what the real card draws and computes, so a profile may only claim that card or one of its architecture
(ADR 0015). The catalogue has one recorded card, an NVIDIA GTX 1660, and the cards of its generation. In the public
statistics about 65 % of Chrome's Windows users have an Intel and 15 % an AMD graphics processor: on those computers the
service could not make a profile at all, and on one with a newer NVIDIA card it named a card of another generation.

Recording every card there is by hand is out of reach, and lists of other people's fingerprints are not an answer
(ADR 0015). But the card that matters is always there: it is in the computer the profiles run on.

## Decision

- The service reads the card the way a page does. It starts the engine for a second or two without a window, on a folder
  of its own, on a route that goes nowhere, with a model whose GPU set does not exist — a set the catalogue does not
  know leaves the surface as it is — and asks a page of the engine's own for WebGL and WebGPU
  (`tools/collector/gpu.js`, the same script that records devices for the catalogue). A blank tab would not do: WebGPU
  is there for secure pages only.
- What it read becomes a GPU set of this service's catalogue, `<data>/catalog/gpu_sets/`, with the id
  `this-computer/<card>-<eight digits of its values>`. Two computers with different values never share an id; the same
  values give the same one. A card that is recorded already with the same values keeps its set.
- The set says how the computer is built (a desktop or a laptop, from the firmware's power profile) and how much memory
  of its own the card has, as DXGI tells the browser.
- Once the card is read, it and the cards of its architecture with the same values are all the generator chooses from,
  whatever other adapters the computer has: on a laptop with two of them, pages are drawn with the one that answered.
  `like_host` takes it, too.
- It is read once an engine is installed, by the first profile that is made if that comes earlier, and again when the
  adapters or Chrome's major version changed. A computer whose only card was recorded in genuine Chrome of that version
  is not read. Software that draws in place of a missing card is refused.
- Graphics that are a part of the processor (Intel's without memory of their own, AMD's "… Graphics" and "610M") are
  sold with that processor and no other, so a profile with them has this computer's number of logical processors. What
  the lists know of the weakest computer with a card gives way to the computer at hand: it has its own card, however
  weak it is.
- Intel's graphics from the sixth to the fourteenth generation of its processors are listed like cards (ADR 0015), each
  with the numbers of logical processors of the Core processors that have it (`chip`, from Intel's specifications). A
  profile that claims a relative of the computer's graphics has one of those numbers, and never more than the computer.
  The speed of a number is that of its slowest processor. Skylake is a family of its own: it decodes fewer video formats
  than the rest of its architecture. Chips that Intel's specifications give no processor for, and those of a few watts,
  which cannot hold their clock, are not listed: their computers claim what they have.
- AMD's are listed the same way: the graphics of the Ryzen processors from Raven Ridge on, and the cards from RX 400 to
  RX 7000. One name (`AMD Radeon(TM) Graphics`) stands for many of them, so only the device number tells which it is.
- A profile starts with what the browser of now gives on the card: limits, extensions and features come from the newest
  reading, name and number from the profile's set. They belong to the architecture and to Chrome's version, and a
  profile whose Chrome was updated must not go on with the list of an older one. Without a reading of the engine's major
  version the profile has the values of its set.
- The set goes with a profile in a transfer file (`gpu-set.json`). There it serves this profile only: it is not offered
  to others, as it is not known to fit that computer.

## Consequences

- Profiles can be made on any Windows computer with a graphics card that Chrome uses.
- On the computer of the recorded card the service reads the same values that genuine Chrome gave.
- Profiles of one computer share its card where its architecture is not listed in `gpu_cards`. That is how real
  computers are, but it is one more value they have in common; more architectures can be listed as data, their sets then
  come from the computer's own.
- Profiles keep the card they were made with. When the computer's is replaced, the validator says so.
- A fingerprint template (`lbm1:…`) names the set and does not carry it.
