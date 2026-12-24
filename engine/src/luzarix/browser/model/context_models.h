// Copyright 2026 The Luzarix Browser Authors
// SPDX-License-Identifier: Apache-2.0

#ifndef LUZARIX_BROWSER_MODEL_CONTEXT_MODELS_H_
#define LUZARIX_BROWSER_MODEL_CONTEXT_MODELS_H_

#include <optional>

#include "base/files/file_path.h"
#include "luzarix/browser/hooks/extension_hardware.h"
#include "luzarix/core/device_model.h"

namespace content {
class BrowserContext;
}

namespace luzarix::model {

// Reads the host's development device model once, at browser start, before any
// network context or renderer process exists (LUZARIX_DEVICE_MODEL,
// development builds only, removed from the environment at once). Official
// builds receive models only over lbc/1 `contexts.open` (SetModelForPath).
void LoadHostModel();

// Associates |profile_path| (`.../Default`) with |model| before the profile's
// BrowserContext is created, or removes the association on close.
void SetModelForPath(const base::FilePath& profile_path,
                     core::DeviceModel model);
void ClearModelForPath(const base::FilePath& profile_path);

// The device model of |context| (nullptr: the host's own requests); nullptr
// when the context runs without one.
const core::DeviceModel* ModelFor(content::BrowserContext* context);

// navigator.deviceMemory of |context|'s model for the request headers
// (row 3); nullopt without a model or with `hardware` left native.
std::optional<float> DeviceMemoryOfContext(content::BrowserContext* context);

// The computer the extensions of |context| read (chrome.system.cpu and
// chrome.system.memory); nothing without a model or with `hardware` native.
hooks::ExtensionHardware ExtensionHardwareOfContext(
    content::BrowserContext* context);

}  // namespace luzarix::model

#endif  // LUZARIX_BROWSER_MODEL_CONTEXT_MODELS_H_
