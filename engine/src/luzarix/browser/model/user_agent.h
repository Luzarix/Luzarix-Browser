// Copyright 2026 The Luzarix Browser Authors
// SPDX-License-Identifier: Apache-2.0

#ifndef LUZARIX_BROWSER_MODEL_USER_AGENT_H_
#define LUZARIX_BROWSER_MODEL_USER_AGENT_H_

#include "luzarix/browser/hooks/user_agent_source.h"
#include "luzarix/core/device_model.h"

namespace luzarix::model {

// User-Agent and Client Hints of |model| (rows 1 and 2): the reduced string,
// the brand lists Chrome greases by its major version, the platform version
// of the claimed OS build.
blink::UserAgentMetadata UserAgentMetadataOf(const core::DeviceModel& model);

// The user agent source of the content hooks: the model of |context|, each
// surface unless diagnostics left it native.
hooks::ModelUserAgent UserAgentOfContext(content::BrowserContext* context);

}  // namespace luzarix::model

#endif  // LUZARIX_BROWSER_MODEL_USER_AGENT_H_
