# 50-capture

A page's pictures are taken by viz's own video capturer (`//luzarix/browser/capture`), which needs no hook. The pointer
is not part of them, so the engine tells its cursor apart (`page.cursor`).

| Patch | Hook | Calls |
|---|---|---|
| `page-cursors.patch` | `RenderWidgetHostViewAura::DisplayCursor()` | `luzarix::hooks::PageShowsCursor()`: the cursor the page wants under the pointer, reported by `luzarix::control::PageEvents` when it changes |
