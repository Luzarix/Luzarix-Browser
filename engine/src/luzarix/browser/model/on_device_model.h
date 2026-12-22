// Copyright 2026 The Luzarix Browser Authors
// SPDX-License-Identifier: Apache-2.0

#ifndef LUZARIX_BROWSER_MODEL_ON_DEVICE_MODEL_H_
#define LUZARIX_BROWSER_MODEL_ON_DEVICE_MODEL_H_

#include <optional>

#include "luzarix/browser/hooks/on_device_model.h"

namespace content {
class BrowserContext;
}

namespace luzarix::model {

// Chrome's on-device model as |context|'s claimed hardware makes it (row 37,
// WU-B2-22): "not eligible" where Chrome would not run it, else downloadable
// until a page starts the download, then downloading. nullopt without a model
// or with `built_in_ai` left native.
std::optional<hooks::ModelAvailability> OnDeviceModelOfContext(
    content::BrowserContext* context);

// A page's create request: the profile's download of the model runs (one per
// context, from the first request on) and every waiting request's monitor sees
// its progress; the request stays pending, as Chrome's does until the model
// has arrived. The download stalls where the profile's seed says
// (core::OnDeviceModelDownloadedShare), so it never completes.
void DownloadModelOfContext(
    content::BrowserContext* context,
    mojo::ScopedMessagePipeHandle client,
    mojo::PendingRemote<hooks::DownloadObserver> monitor);

}  // namespace luzarix::model

#endif  // LUZARIX_BROWSER_MODEL_ON_DEVICE_MODEL_H_
