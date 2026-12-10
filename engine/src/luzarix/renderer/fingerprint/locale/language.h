// Copyright 2026 The Luzarix Browser Authors
// SPDX-License-Identifier: Apache-2.0

#ifndef LUZARIX_RENDERER_FINGERPRINT_LOCALE_LANGUAGE_H_
#define LUZARIX_RENDERER_FINGERPRINT_LOCALE_LANGUAGE_H_

#include <string_view>

namespace luzarix::fingerprint {

// How Blink makes a language the device's default locale (LocaleController:
// ICU's default locale, every isolate and worker told): what `Intl` and the
// number and date formats use when a page names no locale (row 6).
using LocaleApplier = void (*)(std::string_view language);

// Blink registers its applier when it starts (main thread). It runs with the
// model's first language when the model is delivered, at once when it
// already is.
void WhenLocaleDelivered(LocaleApplier applier);

// Runs the applier, when there is one, with the delivered model's first
// language. SetProcessModel() calls it.
void ApplyDeliveredLocale();

}  // namespace luzarix::fingerprint

#endif  // LUZARIX_RENDERER_FINGERPRINT_LOCALE_LANGUAGE_H_
