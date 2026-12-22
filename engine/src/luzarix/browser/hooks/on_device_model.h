// Copyright 2026 The Luzarix Browser Authors
// SPDX-License-Identifier: Apache-2.0

#ifndef LUZARIX_BROWSER_HOOKS_ON_DEVICE_MODEL_H_
#define LUZARIX_BROWSER_HOOKS_ON_DEVICE_MODEL_H_

#include <optional>
#include <utility>

#include "mojo/public/cpp/bindings/pending_remote.h"
#include "mojo/public/cpp/system/message_pipe.h"
#include "services/on_device_model/public/mojom/download_observer.mojom.h"
#include "third_party/blink/public/mojom/ai/ai_manager.mojom-shared.h"

namespace content {
class BrowserContext;
}

// Chrome's on-device model (Gemini Nano) as the claimed hardware of a browser
// context makes it (WU-B2-22): chrome/browser/ai's AIManager asks here before
// its model broker and falls back to the broker. No dependency on content.
namespace luzarix::hooks {

using DownloadObserver = on_device_model::mojom::DownloadObserver;
using ModelAvailability = blink::mojom::ModelAvailabilityCheckResult;

struct OnDeviceModelSource {
  // The availability every Gemini Nano API of |context| answers; nullopt: the
  // context has no model (the broker answers).
  std::optional<ModelAvailability> (*availability)(
      content::BrowserContext* context) = nullptr;
  // A page's create request where the model is downloadable or downloading:
  // the download runs, |client| stays pending, |monitor| sees its progress.
  void (*download)(content::BrowserContext* context,
                   mojo::ScopedMessagePipeHandle client,
                   mojo::PendingRemote<DownloadObserver> monitor) = nullptr;
};

// Installed once by the browser component at start.
void SetOnDeviceModelSource(OnDeviceModelSource source);

std::optional<ModelAvailability> OnDeviceModelAvailability(
    content::BrowserContext* context);

// Runs the download of |context|'s model for a create request. Only called
// after OnDeviceModelAvailability() answered (the source is installed).
void DownloadOnDeviceModel(content::BrowserContext* context,
                           mojo::ScopedMessagePipeHandle client,
                           mojo::PendingRemote<DownloadObserver> monitor);

// A Create* request of AIManager: true when the context's model took it, and
// then |client| and |monitor| are moved out.
template <typename Client>
bool TakeOnDeviceModelCreate(content::BrowserContext* context,
                             mojo::PendingRemote<Client>& client,
                             mojo::PendingRemote<DownloadObserver>& monitor) {
  const auto availability = OnDeviceModelAvailability(context);
  if (availability != ModelAvailability::kDownloadable &&
      availability != ModelAvailability::kDownloading) {
    return false;
  }
  DownloadOnDeviceModel(context, client.PassPipe(), std::move(monitor));
  return true;
}

}  // namespace luzarix::hooks

#endif  // LUZARIX_BROWSER_HOOKS_ON_DEVICE_MODEL_H_
