# 20-fingerprint/identity

Identity surfaces: user agent, Client Hints, hardware (rows 1–3). See `../README.md` for the rules of the hooks.

| Patch | Hook | Calls | Row |
|---|---|---|---|
| `user-agent.patch` | content: `RenderProcessHostImpl::Init()` (renderer's UA and metadata), `ServiceWorkerVersion` and `SharedWorkerHost` start params, navigation `User-Agent` header; `ClientHints::GetUserAgentMetadata()` (request headers); `ProfileNetworkContextService` and `SystemNetworkContextManager` (`NetworkContextParams.user_agent`) | `luzarix::hooks::UserAgentFor(context)`, `UserAgentMetadataFor(context)` | 1, 2 |
| `hardware-concurrency.patch` | `NavigatorConcurrentHardware::hardwareConcurrency()` (windows and workers) | `luzarix::fingerprint::HardwareConcurrency()` | 3 |
