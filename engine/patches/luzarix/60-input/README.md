# 60-input

Input of the API is native: it enters the window host as the platform's events do (`//luzarix/browser/input`), so
Chromium needs a hook only where it asks the platform itself about the mouse.

| Patch | Hook | Calls |
|---|---|---|
| `page-drags.patch` | `WebContentsViewAura::StartDragging()` (before the platform's button is asked for) | `luzarix::hooks::DragsInside()`: the API's pointer drags inside the engine (`luzarix::input::PageDrag`), never with the computer's mouse |
| | `WebContentsViewAura::DragEnteredCallback()`, `PerformDropCallback()`, `EndDrag()` (the screen point the page reads) | `luzarix::hooks::DragPointer()`: the API's pointer instead of the computer's cursor |
