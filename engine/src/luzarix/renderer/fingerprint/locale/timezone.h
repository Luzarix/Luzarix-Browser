// Copyright 2026 The Luzarix Browser Authors
// SPDX-License-Identifier: Apache-2.0

#ifndef LUZARIX_RENDERER_FINGERPRINT_LOCALE_TIMEZONE_H_
#define LUZARIX_RENDERER_FINGERPRINT_LOCALE_TIMEZONE_H_

#include <string_view>

#include "base/time/time.h"

namespace luzarix::fingerprint {

// How Blink makes a time zone the device's own (TimeZoneController: ICU's
// default zone, every isolate and worker told).
using TimeZoneApplier = void (*)(std::string_view timezone_id);

// Blink registers its applier when it starts (main thread). It runs with the
// model's time zone (row 5) when the model is delivered, at once when it
// already is.
void WhenTimeZoneDelivered(TimeZoneApplier applier);

// Runs the applier, when there is one, with the delivered model's time zone.
// SetProcessModel() calls it.
void ApplyDeliveredTimeZone();

// `time` on the page's clock: in ICU's default zone, which `Date` and `Intl`
// go by, for the places where Chromium asks the system for its zone
// (`document.lastModified`). Such a place would tell the computer's own zone.
base::Time::Exploded OnPageClock(base::Time time);

}  // namespace luzarix::fingerprint

#endif  // LUZARIX_RENDERER_FINGERPRINT_LOCALE_TIMEZONE_H_
