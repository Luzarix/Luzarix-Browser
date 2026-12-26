# Engine resources

Files the engine package carries beside `chrome.exe`, in `luzarix/` or where Chromium looks for them
(`engine/build/package.py`).

| File | What | Source |
|---|---|---|
| `language_detection.tflite` | The language detection model of Translate and the `LanguageDetector` API (row 37, WU-B2-22). Chrome downloads it from Google's optimization guide, which needs Google's API key; the engine gives this copy to the optimization guide at start (`--optimization-guide-model-override`). | Chromium `components/test/data/translate/valid_model.tflite` at tag `159.0.8154.58` (BSD-3-Clause, `NOTICE`), SHA-256 `a0956386dc64fd9f4883c8741f950cd60a56859616b159c9e4251c9eb0ac5534` |
| `MEIPreload/` | The sites that may play sound at once, YouTube among them: a page of the list sees it in every Chrome (`AudioContext.state`, `play()`). Chrome carries the list in its package, ungoogled-chromium removes the binary file and its build rule. Checked by `engine/build/words_check.py`. | Chromium `chrome/browser/resources/media/mei_preload/` at tag `159.0.8154.113` (BSD-3-Clause, `NOTICE`), the same bytes as in Google Chrome 159.0.8154.113, SHA-256 of `preloaded_data.pb` `c6070a157b4e28d16fbccbd233e93846ddb070c85e1a1bc64469b7a5f1424fad` |

The dictionaries of hyphenation (`hyphen-data/`) come from the build itself; Chrome downloads them.

A move to a new Chromium version compares each file with the tag's copy (`?format=TEXT` of
`chromium.googlesource.com/chromium/src/+/refs/tags/<version>/components/test/data/translate/valid_model.tflite`).
