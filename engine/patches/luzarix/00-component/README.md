# 00-component

Connects the Luzarix component (`//luzarix`, copied from `engine/src/luzarix`) to the browser.

| Patch | Hook | Calls |
|---|---|---|
| `browser-start-hook.patch` | `ChromeBrowserMainParts::PostBrowserStart()` | `luzarix::OnBrowserStarted()` (`//luzarix/browser`) |
