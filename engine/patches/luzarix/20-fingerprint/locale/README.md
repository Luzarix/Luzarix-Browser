# 20-fingerprint/locale

Locale surfaces: time zone (row 5), language and default locale (row 6), geolocation (row 7), keyboard layout map
(row 22); Network Information later (WU-B2-09). See `../README.md` for the rules of the hooks.

| Patch | Hook | Calls | Row |
|---|---|---|---|
| `timezone-controller.patch` | `TimeZoneController::Init()`, `SetDeviceTimeZone()`, `OnTimeZoneChange()`: the model's zone takes the host's place (ICU default, every isolate and worker told); DevTools overrides still apply on top | `luzarix::fingerprint::WhenTimeZoneDelivered()` | 5 |
| `locale-controller.patch` | Blink `CoreInitializer::Initialize()` (registers at start), `LocaleController` (`InitDeviceLocale`, `SetDeviceLocale`) | `luzarix::fingerprint::WhenLocaleDelivered()`: the model's first language becomes the embedder's locale — ICU's default for `Intl` and number / date formats in every isolate and worker; DevTools overrides still apply on top | 6 |
| `keyboard-layout-map.patch` | content `KeyboardLockServiceImpl::GetKeyboardLayoutMap()` | `luzarix::hooks::KeyboardLayoutMapFor(context)`: the writing-system keys of the model's layout (the tables the native input types with); a layout that cannot type ASCII reports en-US, as Chrome does | 22 |
| `geolocation.patch` | content's default `ContentBrowserClient::OverrideSystemLocationProvider()` | `luzarix::hooks::ModelLocationProvider()`: the host's first context's position (or "position unavailable" when the model blocks geolocation) takes the place of the system and network providers | 7 |
