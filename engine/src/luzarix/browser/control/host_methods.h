// Copyright 2026 The Luzarix Browser Authors
// SPDX-License-Identifier: Apache-2.0

#ifndef LUZARIX_BROWSER_CONTROL_HOST_METHODS_H_
#define LUZARIX_BROWSER_CONTROL_HOST_METHODS_H_

#include "base/values.h"

namespace luzarix::control {

class ContextRegistry;

// The capabilities `host.hello` announces: only what this engine serves over
// lbc/1 today (the service enables features by them, never by version).
base::ListValue AdvertisedCapabilities();

// `host.stats`: the browser process and the live renderers, each renderer with
// the profile of its context.
base::DictValue CollectHostStats(const ContextRegistry& contexts);

// `host.log_level` {category, level}; only `*` changes anything so far.
void ApplyLogLevel(const base::DictValue& params);

}  // namespace luzarix::control

#endif  // LUZARIX_BROWSER_CONTROL_HOST_METHODS_H_
