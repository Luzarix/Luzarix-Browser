# Engine resources

Files the engine package carries beside `chrome.exe` in `luzarix/` (`engine/build/package.py`).

| File | What | Source |
|---|---|---|
| `language_detection.tflite` | The language detection model of Translate and the `LanguageDetector` API (row 37, WU-B2-22). Chrome downloads it from Google's optimization guide, which needs Google's API key; the engine gives this copy to the optimization guide at start (`--optimization-guide-model-override`). | Chromium `components/test/data/translate/valid_model.tflite` at tag `159.0.8154.58` (BSD-3-Clause, `NOTICE`), SHA-256 `a0956386dc64fd9f4883c8741f950cd60a56859616b159c9e4251c9eb0ac5534` |

A move to a new Chromium version compares the file with the tag's copy (`?format=TEXT` of
`chromium.googlesource.com/chromium/src/+/refs/tags/<version>/components/test/data/translate/valid_model.tflite`).
