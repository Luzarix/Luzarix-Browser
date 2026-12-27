# Catalogue data

Every file is `{"format": "lb-catalog/1", "kind": <kind>, "records": [...]}`; every record names its origin
(`public` with a URL, `owner_device` from the collector, or `test`; a service adds `this_computer` and `carried` sets of
its own in its data folder, ADR 0017) and the date it was collected. Bought or leaked
fingerprint databases are never used (plan §1.4, §5.3). A new file must be added to `src/builtin.rs`.

| Folder | Kind | Contents | Source so far |
|---|---|---|---|
| `font_sets/` | `font_sets` | Family names per OS version: base set, Feature-on-Demand packs, sets per display language | Microsoft's "Windows 10 font list" and "Windows 11 font list" (learn.microsoft.com), 2026-12-04. The list names some families only beside a font file (`SimSun-ExtB`) or leaves them out (`Sans Serif Collection`): added where the component of a clean Windows installs them, 2026-12-25. `SimSun-ExtG` came to every Windows 11 with an update (KB5050094, January 2025) and is not in the list, which is of 2022 |
| `gpu_sets/` | `gpu_sets` | WebGL 1/2 parameters, extensions, precisions, WebGPU info, features, limits per GPU and backend, and the GPU's dedicated video memory `vram_mb` (MiB, as DXGI reports it; absent when not collected) | `owner-devices.json`: collector on the owner's devices (`tools/collector/samples/`) |
| `gpu_cards/` | `gpu_cards` | The cards of one GPU architecture: name, PCI device number, desktop or laptop, memory, speed against each other, share; `sold_in`: the processors and the memory of the weakest computer with such a card, screens none of them had, and the source. Every recorded GPU set also stands for its sister cards (`src/family.rs`, ADR 0015) | `nvidia.json`, the generations from GTX 10 to RTX 50: names, numbers and shares of the Apify fingerprint-suite network, numbers checked with the PCI ID list; memory and speed: benchmarks (Turing), the encyclopedia's tables of the series (the others); `sold_in`: makers' data sheets and Notebookcheck, estimates named as such, 2026-12-26 |
| `voice_sets/` | `voice_sets` | `speechSynthesis.getVoices()` per OS and language | `owner-devices.json` (collector) |
| `screens/` | `screens` | screen sizes with available area and shares; `built_in`: sizes of laptops and tablets a desktop does not have | Apify fingerprint-suite network, Chrome desktop per OS (Apache-2.0, `NOTICE`), 2026-12-04 |
| `hardware/` | `hardware` | shares of core counts, `deviceMemory` and WebGL renderers per OS; `desktops`: our estimate of the desktops among the computers with a core count | the same network |
| `codecs/` | `codecs` | `canPlayType` / `MediaSource.isTypeSupported` per OS and GPU class | `owner-devices.json` (collector) |
| `keyboard_layouts/` | `keyboard_layouts` | what the keys of a layout type, and `getLayoutMap()` | `windows.json` (`tools/collector/keyboard_layouts.py`) |

A profile keeps the id and version of a set, not its values. Until the first release a record is corrected in place;
after it a correction is a record with the next version beside the old one, so profiles already made do not change.

macOS font sets come from a collector run on a real Mac: Apple's public lists ("Fonts included with macOS …") mix
installed and downloadable faces and do not say which families a default installation shows.
