# 20-fingerprint

Fingerprint surfaces (`docs/reference/surfaces.md`). Every hook is a few lines that ask one function of
`//luzarix/renderer/fingerprint/<group>/` (renderer) or `//luzarix/browser/hooks` (browser) and fall back to
Chrome's own value when the profile's model leaves the surface native. Values come only from the device model.

| Patch | Hook | Calls | Row |
|---|---|---|---|
| `blink-component.patch` | Blink `core` and `modules/webgl` depend on `//luzarix/renderer/fingerprint` | — | — |

The surface hooks live in one folder per group, each with its README: `identity/`, `locale/`, `screen/`, `graphics/`,
`fonts/`, `media/`, `ai/`. Automation traces (row 28) are in `../90-automation/`. No hook changes pixels, samples or
rectangles after rendering (ADR 0010).
