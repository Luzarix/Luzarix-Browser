# 20-fingerprint/media

Speech and media surfaces: speech voices (row 14), media devices (row 15). See `../README.md` for the rules of the hooks.

| Patch | Hook | Calls | Row |
|---|---|---|---|
| `speech-voices.patch` | content `SpeechSynthesisImpl::AddVoiceListObserver()` and `OnVoicesChanged()` (the voice list, sent when Chrome would send the host's), `Speak()` | `luzarix::hooks::SendModelVoices(context, observer)`: the model's voice set as Chrome sends a list (voiceURI = name, the default voice first); `luzarix::hooks::ToHostVoice(context, utterance)`: a model voice the host lacks speaks with a host voice of its language (Chrome refuses an unknown voice name). Rules of Fury 0041 (BSD-3, `NOTICE`) | 14 |
| `media-devices.patch` | content `MediaDevicesManager::OnDevicesEnumeratedAndRanked()` (the page's enumeration) and the device change notification of a subscription | `luzarix::hooks::LimitMediaDevices(process, translation)` / `LimitMediaDevicesOfType(process, type, devices)`: at most the model's count of each kind, the first devices in Chrome's order, Windows' `default` / `communications` entries kept while a device of the kind stays; devices are only hidden, never invented | 15 |
