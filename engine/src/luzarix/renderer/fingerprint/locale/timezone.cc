// Copyright 2026 The Luzarix Browser Authors
// SPDX-License-Identifier: Apache-2.0

#include "luzarix/renderer/fingerprint/locale/timezone.h"

#include <atomic>
#include <cstdint>
#include <memory>

#include "luzarix/renderer/fingerprint/process_model.h"
#include "third_party/icu/source/i18n/unicode/timezone.h"

namespace luzarix::fingerprint {

namespace {

constinit std::atomic<TimeZoneApplier> g_applier{nullptr};

}  // namespace

void WhenTimeZoneDelivered(TimeZoneApplier applier) {
  g_applier.store(applier, std::memory_order_release);
  ApplyDeliveredTimeZone();
}

void ApplyDeliveredTimeZone() {
  const TimeZoneApplier applier = g_applier.load(std::memory_order_acquire);
  const core::DeviceModel* model = ModelFor("timezone");
  if (applier && model && !model->timezone.empty()) {
    applier(model->timezone);
  }
}

base::Time::Exploded OnPageClock(base::Time time) {
  const std::unique_ptr<icu::TimeZone> zone(icu::TimeZone::createDefault());
  int32_t standard = 0;
  int32_t daylight = 0;
  UErrorCode status = U_ZERO_ERROR;
  zone->getOffset(time.InMillisecondsFSinceUnixEpoch(), /*local=*/false,
                  standard, daylight, status);
  base::Time::Exploded exploded;
  (time + base::Milliseconds(standard + daylight)).UTCExplode(&exploded);
  return exploded;
}

}  // namespace luzarix::fingerprint
