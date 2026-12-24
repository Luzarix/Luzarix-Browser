# 20-fingerprint/locale

Locale surfaces: time zone (row 5), geolocation (row 7), keyboard layout map (row 22); Network Information later
(WU-B2-09). The languages and the default locale (row 6) need no patch: the host starts in the interface locale Chrome
has for the model's language (`intl.app_locale`, ADR 0008), and `Intl` follows it as in Chrome. See `../README.md` for
the rules of the hooks.

| Patch | Hook | Calls | Row |
|---|---|---|---|
| `timezone-controller.patch` | `TimeZoneController::Init()`, `SetDeviceTimeZone()`, `OnTimeZoneChange()`: the model's zone takes the host's place (ICU default, every isolate and worker told); DevTools overrides still apply on top | `luzarix::fingerprint::WhenTimeZoneDelivered()` | 5 |
| `keyboard-layout-map.patch` | content `KeyboardLockServiceImpl::GetKeyboardLayoutMap()` | `luzarix::hooks::KeyboardLayoutMapFor(context)`: the writing-system keys of the model's layout (`keyboard_keys` of the model, which the native input types with); a layout that cannot type ASCII reports en-US, as Chrome does | 22 |
| `geolocation.patch` | content's default `ContentBrowserClient::OverrideSystemLocationProvider()` | `luzarix::hooks::ModelLocationProvider()`: the host's first context's position (or "position unavailable" when the model blocks geolocation) takes the place of the system and network providers | 7 |
