# 20-fingerprint/ai

Chrome's built-in AI (row 37, WU-B2-22). See `../README.md` for the rules of the hooks.

| Patch | Hook | Calls | Row |
|---|---|---|---|
| `on-device-model.patch` | chrome `AIManager::CanCreateSession()` (both), `CanCreateSessionWithConfig()` (the availability of LanguageModel, Summarizer, Writer, Rewriter, Proofreader, also the first step of their `create()`), and `CreateLanguageModel()`, `CreateSummarizer()`, `CreateProofreader()`, `CreateWriter()`, `CreateRewriter()` before the model broker | `luzarix::hooks::OnDeviceModelAvailability(context)`: Gemini Nano as Chrome 159 offers it on the claimed hardware ("downloadable", then "downloading"; "unavailable" with "not eligible" below its GPU / CPU thresholds); `luzarix::hooks::TakeOnDeviceModelCreate(context, client, monitor)`: a create request where the model is downloadable waits for the profile's download, whose monitor sees its progress | 37 |

`LanguageDetector` needs no hook: the engine gives the optimization guide Chromium's language detection model at start
(`--optimization-guide-model-override`). `Translator` needs none either: the service places TranslateKit and language
packs in the host's folder, where Chrome's component installers find them.
