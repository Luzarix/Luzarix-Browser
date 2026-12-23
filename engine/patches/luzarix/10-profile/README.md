# 10-profile

Profiles: their data key, the delivery of the device model through the browser context, their place outside the
host's user data folder, and what keeps a moved profile the same browser to a site (plan §4.6 rows 2, 3, 9).

| Patch | Hook | Calls |
|---|---|---|
| `data-key-provider.patch` | `BrowserProcessImpl::PreMainMessageLoopRun()`, before Chrome's key providers | `luzarix::profile::AddDataKeyProvider()`: the profile's data key (tag `l10`, precedence 20) encrypts cookies, passwords and every other encrypted field; in a host the service controls, the key comes with the first `contexts.open` and the provider answers then |
| `device-model-delivery.patch` | `ChromeContentBrowserClient::RenderProcessWillLaunch()` | `luzarix::OnRenderProcessWillLaunch()`: the model of the host's context goes to the renderer over the channel-associated `luzarix.mojom.RendererModel`, ahead of every frame and worker; the renderer receives it through `00-component/renderer-start-hook.patch` |
| `profile-context.patch` | `ProfileManager::IsAllowedProfilePath()` | `luzarix::profile::IsAllowedExternalProfilePath()`: the profile folder `contexts.open` named, outside the host's own user data folder (Chrome loads the host's own start profile before any context exists) |
| | `ProfileManager::GetLastUsedProfileDir()` | `luzarix::profile::OpenedProfilePath()`: the open context is Chrome's last used profile, so tabs and contexts a DevTools client (or a service of Chrome) opens belong to it, never to an empty profile without a device model |
| | `ProfileManager::AddProfileToStorage()` | `luzarix::profile::IsExternalProfilePath()`: such a folder gets no entry in Chrome's profile attributes storage, which keys entries by the folder's name inside the user data folder (an entry there pointed at the wrong folder and crashed the browser at the first `contexts.open`, 2026-12-17) |
| | `ProfileImpl::ShouldRestoreOldSessionCookies()` | `luzarix::profile::RestoreSessionFor()`: the context's `restore_session`, known before its network context is made, so session cookies survive a stop and a move |
| | `ProfileNetworkContextService::ConfigureNetworkContextParamsInternal()` | `luzarix::profile::BindProfileCookieEncryption()`: the profile's cookies under its own data key (also in a pooled host) |
| `portable-session-keys.patch` | `UnexportableKeyTaskManager::GetUnexportableKeyProvider()` | `luzarix::hooks::MakeDbscKeyProvider()`: device-bound session keys (DBSC) are software keys sealed under the profile's data key and move with it |
| | `CreatePrefHashStore()` of tracked preferences (+ a `PrefHashStoreImpl` constructor with a given device id) | `luzarix::hooks::PreferenceDeviceIdFor()`: Secure Preferences are signed with an id derived from the profile's data key instead of the computer's, so a moved profile keeps its settings and extensions |
| `storage-service.patch` | `ChromeContentBrowserClient::GetSandboxedStorageServiceDataDirectory()` | `luzarix::StorageServiceInBrowserProcess()`: in a host the service controls the storage service runs in the browser process — a sandboxed one reaches only the host's user data folder, and a context's local storage outside it never opened (`contexts.digest` waited on it; 2026-12-18). Written from `engine/patches/specs/storage_service.py` |
