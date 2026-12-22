// Copyright 2026 The Luzarix Browser Authors
// SPDX-License-Identifier: Apache-2.0

#ifndef LUZARIX_BROWSER_MODEL_LANGUAGE_DETECTION_MODEL_H_
#define LUZARIX_BROWSER_MODEL_LANGUAGE_DETECTION_MODEL_H_

namespace luzarix::model {

// The language detection model of Translate and the LanguageDetector API
// (row 37, WU-B2-22). Chrome downloads it from Google's optimization guide
// soon after its first start, so LanguageDetector is "available" almost
// everywhere; that service needs Google's API key. The engine package carries
// Chromium's copy of the model (`luzarix/language_detection.tflite` beside
// chrome.exe), given to the optimization guide as a model override at start.
// Nothing when the file is missing (a development build) or the command line
// already names an override.
void UseLanguageDetectionModel();

}  // namespace luzarix::model

#endif  // LUZARIX_BROWSER_MODEL_LANGUAGE_DETECTION_MODEL_H_
