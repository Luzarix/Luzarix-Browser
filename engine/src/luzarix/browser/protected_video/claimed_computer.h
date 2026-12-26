// Copyright 2026 The Luzarix Browser Authors
// SPDX-License-Identifier: Apache-2.0

#ifndef LUZARIX_BROWSER_PROTECTED_VIDEO_CLAIMED_COMPUTER_H_
#define LUZARIX_BROWSER_PROTECTED_VIDEO_CLAIMED_COMPUTER_H_

#include "luzarix/browser/hooks/protected_video.h"

namespace luzarix::protected_video {

// Adds PlayReady with hardware protection to |capabilities| when Chrome on
// |context|'s claimed computer offers it (row 17). Windows' own PlayReady is
// neither asked nor started: its process reaches the internet past the
// profile's route, and its answer would be this computer's.
void OfferAsClaimedComputer(content::BrowserContext* context,
                            hooks::KeySystemCapabilities& capabilities);

// Media keys for a page of |origin|, after the time Chrome takes to make them.
// They refuse every license request, which Windows would sign with keys of
// this computer; Chrome's own rule for a site whose protected video failed
// then answers without PlayReady there, and the site takes Widevine.
void MakeStandInKeys(content::BrowserContext* context,
                     const url::Origin& origin,
                     hooks::CreateCdmCallback callback);

}  // namespace luzarix::protected_video

#endif  // LUZARIX_BROWSER_PROTECTED_VIDEO_CLAIMED_COMPUTER_H_
