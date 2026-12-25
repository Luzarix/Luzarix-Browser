// Copyright 2026 The Luzarix Browser Authors
// SPDX-License-Identifier: Apache-2.0

#ifndef LUZARIX_BROWSER_HOOKS_PROTECTED_VIDEO_H_
#define LUZARIX_BROWSER_HOOKS_PROTECTED_VIDEO_H_

#include <string>

#include "base/containers/flat_map.h"
#include "media/base/key_system_capability.h"
#include "media/mojo/mojom/interface_factory.mojom.h"

namespace content {
class BrowserContext;
}

namespace url {
class Origin;
}

// PlayReady with hardware protection as the claimed computer of a browser
// context has it (row 17, WU-B2-23). //content asks here; without a source it
// keeps Chrome's own answer. No dependency on content.
namespace luzarix::hooks {

using KeySystemCapabilities =
    base::flat_map<std::string, media::KeySystemCapability>;
using CreateCdmCallback =
    media::mojom::InterfaceFactory::CreateCdmCallback;

// Chrome's name of it; a page may also ask for its hardware variant, which
// Blink makes this one.
inline constexpr char kHardwareProtectedVideo[] =
    "com.microsoft.playready.recommendation";

struct ProtectedVideoSource {
  // Adds what the claimed computer of |context| offers a page to
  // |capabilities|.
  void (*offer)(content::BrowserContext* context,
                KeySystemCapabilities& capabilities) = nullptr;
  // Makes the media keys a page of |origin| asked for.
  void (*make_keys)(content::BrowserContext* context,
                    const url::Origin& origin,
                    CreateCdmCallback callback) = nullptr;
};

// Installed once by the browser component at start.
void SetProtectedVideoSource(ProtectedVideoSource source);

void OfferProtectedVideo(content::BrowserContext* context,
                         KeySystemCapabilities& capabilities);

// True when |key_system| is kHardwareProtectedVideo and the source took
// |callback|: Windows' own PlayReady is never started.
bool TakeProtectedVideoKeys(content::BrowserContext* context,
                            const std::string& key_system,
                            const url::Origin& origin,
                            CreateCdmCallback& callback);

}  // namespace luzarix::hooks

#endif  // LUZARIX_BROWSER_HOOKS_PROTECTED_VIDEO_H_
