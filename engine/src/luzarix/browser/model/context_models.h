// Copyright 2026 The Luzarix Browser Authors
// SPDX-License-Identifier: Apache-2.0

#ifndef LUZARIX_BROWSER_MODEL_CONTEXT_MODELS_H_
#define LUZARIX_BROWSER_MODEL_CONTEXT_MODELS_H_

#include "luzarix/core/device_model.h"

namespace content {
class BrowserContext;
}

namespace luzarix::model {

// Reads the host's device model once, at browser start, before any network
// context or renderer process exists. Until lbc/1 opens contexts (WU-B2-06)
// it comes in LUZARIX_DEVICE_MODEL (the JSON of lbc/1's "model"; development
// builds only), removed from the environment at once. A malformed model ends
// the browser: a profile never runs on Chrome's own values by mistake.
void LoadHostModel();

// The device model of |context| (nullptr: the host's own requests); nullptr
// when the host runs without one. An isolated host runs one profile
// (ADR 0004): every context of it, incognito included, has the host's model.
const core::DeviceModel* ModelFor(content::BrowserContext* context);

}  // namespace luzarix::model

#endif  // LUZARIX_BROWSER_MODEL_CONTEXT_MODELS_H_
