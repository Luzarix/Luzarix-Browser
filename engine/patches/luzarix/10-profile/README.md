# 10-profile

Profiles: their data key, the delivery of the device model through the browser context, later their place outside
the host's user data folder.

| Patch | Hook | Calls |
|---|---|---|
| `data-key-provider.patch` | `BrowserProcessImpl::PreMainMessageLoopRun()`, before Chrome's key providers | `luzarix::profile::AddDataKeyProvider()`: the profile's data key (tag `l10`, precedence 20) encrypts cookies and passwords |
| `device-model-delivery.patch` | `ChromeContentBrowserClient::RenderProcessWillLaunch()` | `luzarix::OnRenderProcessWillLaunch()`: the model of the host's context goes to the renderer over the channel-associated `luzarix.mojom.RendererModel`, ahead of every frame and worker |
| | `ChromeContentRendererClient::RenderThreadStarted()` | `luzarix::renderer::OnRenderThreadStarted()`: the renderer's receiver of the model (`//luzarix/renderer`) |
