# 20-fingerprint/locale

Locale surfaces: time zone (row 5); language, geolocation, keyboard later (WU-B2-09). See `../README.md` for the rules of the hooks.

| Patch | Hook | Calls | Row |
|---|---|---|---|
| `timezone-controller.patch` | `TimeZoneController::Init()`, `SetDeviceTimeZone()`, `OnTimeZoneChange()`: the model's zone takes the host's place (ICU default, every isolate and worker told); DevTools overrides still apply on top | `luzarix::fingerprint::WhenTimeZoneDelivered()` | 5 |
| `locale-controller.patch` | Blink `CoreInitializer::Initialize()` (registers at start), `LocaleController` (`InitDeviceLocale`, `SetDeviceLocale`) | `luzarix::fingerprint::WhenLocaleDelivered()`: the model's first language becomes the embedder's locale — ICU's default for `Intl` and number / date formats in every isolate and worker; DevTools overrides still apply on top | 6 |
