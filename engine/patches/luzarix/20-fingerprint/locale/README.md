# 20-fingerprint/locale

Locale surfaces: time zone (row 5); language, geolocation, keyboard later (WU-B2-09). See `../README.md` for the rules of the hooks.

| Patch | Hook | Calls | Row |
|---|---|---|---|
| `timezone-controller.patch` | `TimeZoneController::Init()`, `SetDeviceTimeZone()`, `OnTimeZoneChange()`: the model's zone takes the host's place (ICU default, every isolate and worker told); DevTools overrides still apply on top | `luzarix::fingerprint::WhenTimeZoneDelivered()` | 5 |
