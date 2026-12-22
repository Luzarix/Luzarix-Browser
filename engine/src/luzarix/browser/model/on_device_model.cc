// Copyright 2026 The Luzarix Browser Authors
// SPDX-License-Identifier: Apache-2.0

#include "luzarix/browser/model/on_device_model.h"

#include <array>
#include <cstdint>
#include <memory>
#include <utility>
#include <vector>

#include "base/functional/bind.h"
#include "base/location.h"
#include "base/supports_user_data.h"
#include "base/time/time.h"
#include "base/timer/timer.h"
#include "content/public/browser/browser_context.h"
#include "luzarix/browser/model/context_models.h"
#include "luzarix/core/ai/on_device_model.h"
#include "mojo/public/cpp/bindings/remote.h"

namespace luzarix::model {

namespace {

// Blink's create monitor takes progress in these units and checks them.
constexpr uint64_t kProgressMax = 0x10000;
// Chrome keeps the last tenth of the progress back until the model has loaded
// (`ai_model_unloadable_progress_percent`).
constexpr double kLoadableShare = 0.9;
constexpr base::TimeDelta kTick = base::Seconds(1);
const char kDownloadKey[] = "luzarix-on-device-model-download";

// One page's create request, waiting for the model.
struct Waiting {
  mojo::ScopedMessagePipeHandle client;
  mojo::Remote<hooks::DownloadObserver> monitor;
  uint64_t sent = 0;
};

// The model's download of one context, from the first create request on.
class Download : public base::SupportsUserData::Data {
 public:
  explicit Download(const std::array<uint8_t, 32>& seed)
      : seed_(seed), started_(base::TimeTicks::Now()) {}

  void Add(mojo::ScopedMessagePipeHandle client,
           mojo::PendingRemote<hooks::DownloadObserver> monitor) {
    Waiting waiting{std::move(client)};
    if (monitor) {
      // Blink expects the first update of a monitor to be zero.
      waiting.monitor.Bind(std::move(monitor));
      waiting.monitor->OnDownloadProgressUpdate(0, kProgressMax);
    }
    waiting_.push_back(std::move(waiting));
    if (!timer_.IsRunning()) {
      timer_.Start(FROM_HERE, kTick,
                   base::BindRepeating(&Download::Tick,
                                       base::Unretained(this)));
    }
  }

 private:
  void Tick() {
    const double seconds = (base::TimeTicks::Now() - started_).InSecondsF();
    const auto progress = static_cast<uint64_t>(
        core::OnDeviceModelDownloadedShare(seed_, seconds) * kLoadableShare *
        kProgressMax);
    std::erase_if(waiting_, [](const Waiting& waiting) {
      return waiting.client->QuerySignalsState().peer_closed();
    });
    for (Waiting& waiting : waiting_) {
      if (waiting.monitor.is_connected() && progress > waiting.sent) {
        waiting.sent = progress;
        waiting.monitor->OnDownloadProgressUpdate(progress, kProgressMax);
      }
    }
    if (waiting_.empty()) {
      timer_.Stop();
    }
  }

  const std::array<uint8_t, 32> seed_;
  const base::TimeTicks started_;
  std::vector<Waiting> waiting_;
  base::RepeatingTimer timer_;
};

}  // namespace

std::optional<hooks::ModelAvailability> OnDeviceModelOfContext(
    content::BrowserContext* context) {
  const core::DeviceModel* model = ModelFor(context);
  if (!model || !core::SurfaceOn(*model, "built_in_ai")) {
    return std::nullopt;
  }
  if (!core::OnDeviceModelEligible(*model)) {
    return hooks::ModelAvailability::kUnavailableModelNotEligible;
  }
  return context->GetUserData(kDownloadKey)
             ? hooks::ModelAvailability::kDownloading
             : hooks::ModelAvailability::kDownloadable;
}

void DownloadModelOfContext(
    content::BrowserContext* context,
    mojo::ScopedMessagePipeHandle client,
    mojo::PendingRemote<hooks::DownloadObserver> monitor) {
  const core::DeviceModel* model = ModelFor(context);
  if (!model) {
    return;
  }
  auto* download = static_cast<Download*>(context->GetUserData(kDownloadKey));
  if (!download) {
    auto created = std::make_unique<Download>(model->noise.seed);
    download = created.get();
    context->SetUserData(kDownloadKey, std::move(created));
  }
  download->Add(std::move(client), std::move(monitor));
}

}  // namespace luzarix::model
