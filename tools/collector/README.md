# Device collector

`index.html` + `gpu.js` + `collector.js` read in Chrome what any website can read of a device — WebGL 1/2 parameters,
extensions and shader precisions, WebGPU adapter info, features and limits, speech voices, codec answers, the
keyboard layout map, available font families, cores, memory, screen, audio — and produce an `lb-collector/1` result.
Nothing is sent anywhere: the page shows the result and saves it as a file. Use it only on **your own** devices.

The service turns a result into catalogue records (`lb-catalog` `collected.rs`): a GPU set, a voice set, a codec set
and a keyboard layout, with origin `owner_device`. Window, screen and language values of the device come from its OS
("like this computer", `lb-platform` `host`), not from the page.

The graphics card's part, `gpu.js`, is also what the service reads the card of its own computer with
([ADR 0017](../../docs/development/adr/0017-the-computers-own-card.md)).

## Run without a window

```
python tools/collector/run.py --chrome <chrome.exe> --out <result.json>
```

serves the page on 127.0.0.1 only, opens it in Chrome without a window (fresh temporary profile, real GPU through
ANGLE / D3D11, no sandbox because it opens only this local page) and saves what the page posts back to the same local
server. Chrome for Testing works (unpack it anywhere and pass its `chrome.exe`).

A page cannot read the GPU's dedicated video memory, so the runner asks the OS and adds it to the result as the
top-level `vram_mb` (MiB). Windows: DXGI (`DedicatedVideoMemory`, the same number a program sees through
`IDXGIAdapter1::GetDesc1`; the adapter is the one whose PCI device id the ANGLE renderer string names). macOS: the
`system_profiler` VRAM of a card with its own memory; Apple silicon shares the system's memory and gets no value. The
key is left out when the value cannot be told. `python tools/collector/video_memory.py` lists the adapters and their
memory; with a hand-run page (the page's own "save" button) add `vram_mb` to the file by hand. The catalogue's GPU
set takes it as `vram_mb`; the engine decides Chrome's built-in AI by it (more than 4 GiB: the GPU path).

`samples/` keeps results of the project's reference devices without personal fields (time zone, languages); the catalogue files
`data/*/reference-devices.json` are made from them (`LB_WRITE_CATALOG=1 cargo test -p lb-catalog --test collected`).

## Tables that come from no device

- `keyboard_layouts.py` reads the keyboard libraries of Windows (`kbd*.dll`) into the catalogue's keyboard layouts;
  nothing is installed and the computer's own input languages stay as they are.
- `readings.py` turns the Unicode Han Database into the readings the service types Chinese and Japanese by
  (`lb-humanize/data/readings/`).
