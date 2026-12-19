# 20-fingerprint/identity

Identity surfaces: user agent, Client Hints, hardware (rows 1–3). See `../README.md` for the rules of the hooks.

| Patch | Hook | Calls | Row |
|---|---|---|---|
| `user-agent.patch` | content: `RenderProcessHostImpl::Init()` (renderer's UA and metadata), `ServiceWorkerVersion` and `SharedWorkerHost` start params, navigation `User-Agent` header; `ClientHints::GetUserAgentMetadata()` (request headers); `ProfileNetworkContextService` and `SystemNetworkContextManager` (`NetworkContextParams.user_agent`) | `luzarix::hooks::UserAgentFor(context)`, `UserAgentMetadataFor(context)` | 1, 2 |
| `hardware-concurrency.patch` | `NavigatorConcurrentHardware::hardwareConcurrency()` (windows and workers) | `luzarix::fingerprint::HardwareConcurrency()` | 3 |
| `device-memory.patch` | `NavigatorDeviceMemory::deviceMemory()` (windows and workers); content `AddDeviceMemoryHeader()` (`Device-Memory`, `Sec-CH-Device-Memory` of navigations); Blink `FrameFetchContext` (the same headers of subresource requests, written from the spec `engine/patches/specs/device_memory.py`); Blink `AddWorkerIsolate()` (each worker isolate) | `luzarix::fingerprint::DeviceMemory()`, `luzarix::hooks::DeviceMemoryFor(context)`, `luzarix::fingerprint::LimitHeapToModel(isolate)` (the main isolate's limit is lowered when the model arrives) | 3 |
| `battery.patch` | `BatteryStatusService::AddCallback()` (ungoogled-chromium already passes fixed desktop values) | `luzarix::hooks::HostBattery()`: a laptop model's level and charging state, both time estimates unknown; a model without a battery keeps the desktop values | 21 |
| `storage-quota.patch` | `QuotaDeviceInfoHelper::AmountOfTotalDiskSpace()` | `luzarix::hooks::HostDiskBytes()`: the storage quota (`navigator.storage.estimate()`) is a share of the model's disk; the real free space still limits what can be stored, as on a device with a disk of that size and that full | 20 |
| `chrome-launches.patch` | `ChromeFeatureListCreator::SetUpFieldTrials()` (before the feature list exists) | `luzarix::hooks::AddChromeLaunches(command_line)`: the field-trial launches of Google Chrome of this version that pages can see (`core/chrome/launches.h`, written by `engine/build/chrome_launches.py` from the public stable seed) join `--enable-features` / `--disable-features`; a feature the command line names keeps its state | 36 |
