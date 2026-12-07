# 00-component

Connects the Luzarix component (`//luzarix`, copied from `engine/src/luzarix`) to the browser.

| Patch | Hook | Calls |
|---|---|---|
| `browser-start-hook.patch` | `ChromeBrowserMainParts::PreCreateThreads()`, before any profile, network context or renderer | `luzarix::OnBrowserProcessStarting()` (`//luzarix/browser`): the host's device model, the user agent source |
| | `ChromeBrowserMainParts::PostBrowserStart()` | `luzarix::OnBrowserStarted()` (`//luzarix/browser`) |
| `renderer-start-hook.patch` | `ChromeContentRendererClient::RenderThreadStarted()` | `luzarix::renderer::OnRenderThreadStarted()` (`//luzarix/renderer`): the device model receiver |
| | `ChromeContentRendererClient::RenderFrameCreated()` | `luzarix::renderer::OnRenderFrameCreated()`: the tracer helper of the frame |
