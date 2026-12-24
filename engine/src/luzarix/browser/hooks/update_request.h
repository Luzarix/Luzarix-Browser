// Copyright 2026 The Luzarix Browser Authors
// SPDX-License-Identifier: Apache-2.0

#ifndef LUZARIX_BROWSER_HOOKS_UPDATE_REQUEST_H_
#define LUZARIX_BROWSER_HOOKS_UPDATE_REQUEST_H_

#include <memory>

#include "components/update_client/protocol_handler.h"
#include "luzarix/core/device_model.h"

class GURL;

namespace content {
class BrowserContext;
}

// Chrome tells Google's update server about the computer when a profile looks
// for new versions of its extensions, and names the system when it downloads
// one from the store: both are the profile's own requests, so it is the
// computer its pages see. No dependency on content.
namespace luzarix::hooks {

// The device model of a context; null: native.
using UpdateModelSource =
    const core::DeviceModel* (*)(content::BrowserContext* context);

// Installed once by the browser component at start.
void SetUpdateModelSource(UpdateModelSource source);

// |chrome| with the computer of |context|'s model in every request it writes.
std::unique_ptr<update_client::ProtocolHandlerFactory> WithModelSystem(
    content::BrowserContext* context,
    std::unique_ptr<update_client::ProtocolHandlerFactory> chrome);

// |url|: the address of a package (UpdateQueryParams::Get()).
GURL WithModelSystem(content::BrowserContext* context, const GURL& url);

}  // namespace luzarix::hooks

#endif  // LUZARIX_BROWSER_HOOKS_UPDATE_REQUEST_H_
