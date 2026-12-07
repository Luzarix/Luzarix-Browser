// Copyright 2026 The Luzarix Browser Authors
// SPDX-License-Identifier: Apache-2.0

#ifndef LUZARIX_BROWSER_HOOKS_USER_AGENT_SOURCE_H_
#define LUZARIX_BROWSER_HOOKS_USER_AGENT_SOURCE_H_

#include <optional>
#include <string>

#include "third_party/blink/public/common/user_agent/user_agent_metadata.h"

namespace content {
class BrowserContext;
}

// The user agent of a browser context's device model, for the layers below
// //chrome (content, components) that ask for "the" user agent: they ask
// here with their context first and fall back to Chrome's own value. This
// target depends on nothing of content, so content can depend on it.
namespace luzarix::hooks {

struct ModelUserAgent {
  // The User-Agent string; absent leaves Chrome's own.
  std::optional<std::string> user_agent;
  // Client Hints and navigator.userAgentData; absent leaves Chrome's own.
  std::optional<blink::UserAgentMetadata> metadata;
};

// Computes the user agent of |context| (nullptr: the host's own requests).
using UserAgentSource = ModelUserAgent (*)(content::BrowserContext* context);

// Installed once by the browser component at start, before any network
// context or renderer process exists.
void SetUserAgentSource(UserAgentSource source);

std::optional<std::string> UserAgentFor(content::BrowserContext* context);
std::optional<blink::UserAgentMetadata> UserAgentMetadataFor(
    content::BrowserContext* context);

}  // namespace luzarix::hooks

#endif  // LUZARIX_BROWSER_HOOKS_USER_AGENT_SOURCE_H_
