# 0015 — A profile claims a graphics card of the computer's own generation, not always the computer's own card

- Status: accepted
- Date: 2026-12-24

## Context

The catalogue had one recorded GPU set, so every profile made on a computer named the same card. That is no sign of an
antidetect browser by itself — many people have that card — but it is one more value all profiles of a computer share.

A page does not have to believe the name. It reads back pictures and computations, which the real card makes, and it can
time them. A name that does not fit them is what detection services report as masking. Lists of ready-made fingerprints
of other computers fail there: every value agrees with the others on paper, and the picture is still that of the real
card. Hiding the picture behind noise is noticed even more easily (ADR 0010).

What a card draws and computes follows its architecture: the cards of one generation are built from the same units with
the same driver code, only more or fewer of them. Their WebGL limits and extensions, WebGPU features and
`GPUAdapterInfo.architecture` are the same. They differ in the name and device number of the renderer string, the memory
and the speed.

## Decision

- The catalogue gets `gpu_cards`: the cards of one architecture with their PCI device numbers, the kind of computer,
  memory, speed against each other, and their share among real Chrome users on Windows. Only cards that the public
  statistics have seen are listed, with the exact names and numbers they were seen with.
- Every recorded GPU set also stands for the other cards of its architecture: the catalogue makes a set for each, with
  the recorded values and the card's own name, number, memory and class. Their origin is `derived`.
- The generator chooses among the cards of the computer's vendor and architecture that are at most a fifth faster than
  the real one and have no more memory, as often as real people have them. A fifth is how far apart cards of one name
  are (factory clocks, coolers, power limits of laptops). A computer whose card is not listed is treated as before: any
  set of its vendor.
- A claimed device is one that was sold. The cards of an architecture come with what is known of the computers sold with
  them (`sold_in`): the logical processors and the memory of the weakest one, and screens none of them had. The
  generator puts only such parts together. Where the profile may not claim that many processors, because the computer
  has fewer or fewer are wished for, it draws a desktop; it never raises the number. Only pairs that were not sold are
  closed, as far as data sheets show it (one custom-built laptop with a desktop processor is left out on purpose); what
  is not certain stays possible.
- The public statistics know every value alone, over desktops and laptops together. Drawn one by one they made desktops
  with the panel of a Surface, two processors beside a GTX 1660, or 30 bits of colour without HDR: every value common,
  the computer unheard of. So the weights ask how many of the computers with a value are of the class: for the screens
  by their scale and shape, for the processors by an estimate kept beside the statistics (`desktops`); panels only
  laptops have (`built_in`) do not go into a desktop, and memory grows with the processors. The validator warns about
  the same in profiles changed by hand (`gpu.sold_together`, `screen.size_of_a_monitor`, `screen.color_depth_fits_hdr`,
  `memory.enough_for_os`, `hardware.memory_within_host`).
- Another card can still be chosen by hand. The validator then warns (`gpu.draws_like_host`), and refuses another vendor
  as before (`hardware.within_host`).
- A profile "like this computer" keeps the computer's own card.

## Consequences

- 3000 models on a computer with 6 logical processors have 265 different looks (what a site ties visits together by),
  and 100 profiles made there one after another have 100: a new profile looks at the existing ones first.
- On a computer with a GTX 1660 profiles name seven desktop cards and, with 8 logical processors or more, ten of
  laptops. A computer with fewer makes desktops only, and refuses a laptop that is asked for.
- Existing profiles keep their pinned set.
- Pictures without text stay equal among profiles of one computer, as they are among real computers with cards of one
  generation (ADR 0012).
- That two cards of one generation draw the same bit for bit rests on their common design, not on a measurement of each
  card. Where a detection site disagrees for a card, that card leaves the list.
- Only NVIDIA's Turing cards are listed, because only one of them is recorded. A computer with another card needs a
  record of its own first, which the service makes since ADR 0017; its sisters then come from the table of its
  architecture.
