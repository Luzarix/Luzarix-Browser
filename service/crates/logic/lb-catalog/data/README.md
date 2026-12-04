# Catalogue data

Every file is `{"format": "lb-catalog/1", "kind": <kind>, "records": [...]}`; every record names its origin
(`public` with a URL, `owner_device` from the collector, or `test`) and the date it was collected. Bought or leaked
fingerprint databases are never used (plan §1.4, §5.3). A new file must be added to `src/builtin.rs`.

| Folder | Kind | Contents | Source so far |
|---|---|---|---|
| `font_sets/` | `font_sets` | Family names per OS version: base set, Feature-on-Demand packs, sets per display language | Microsoft's "Windows 10 font list" and "Windows 11 font list" (learn.microsoft.com), 2026-12-04 |
| `gpu_sets/` | `gpu_sets` | WebGL 1/2 parameters, extensions, precisions, WebGPU info, features, limits per GPU and backend | collector runs on the owner's devices (WU-B2-04) |
| `voice_sets/` | `voice_sets` | `speechSynthesis.getVoices()` per OS and language | collector (WU-B2-04) |
| `screens/` | `screens` | screen sizes with available area and shares | Apify fingerprint-suite network, Chrome desktop per OS (Apache-2.0, `NOTICE`), 2026-12-04 |
| `hardware/` | `hardware` | shares of core counts, `deviceMemory` and WebGL renderers per OS | the same network |
| `codecs/` | `codecs` | `canPlayType` / `MediaSource.isTypeSupported` per OS and GPU class | collector (WU-B2-04) |
| `keyboard_layouts/` | `keyboard_layouts` | `getLayoutMap()` per layout | collector (WU-B2-04) |

macOS font sets come from a collector run on a real Mac: Apple's public lists ("Fonts included with macOS …") mix
installed and downloadable faces and do not say which families a default installation shows.
