// Copyright 2026 The Luzarix Browser Authors
// SPDX-License-Identifier: Apache-2.0

#ifndef LUZARIX_BROWSER_CONTROL_DRAWN_DOCUMENT_H_
#define LUZARIX_BROWSER_CONTROL_DRAWN_DOCUMENT_H_

#include <optional>

#include "base/functional/callback_forward.h"
#include "base/time/time.h"

namespace content {
class RenderFrameHost;
}

namespace luzarix::control {

// Since when the document in the main frame |frame| is known to have drawn;
// until it has, Chrome drops what a person presses there.
std::optional<base::TimeTicks> DrawnSince(content::RenderFrameHost& frame);

// Runs |done| once the document of |frame| has drawn, which DrawnSince() knows
// from then on; with false when the document went away meanwhile or has no
// process yet. A page in the background does not draw: nothing is told then.
void WhenDrawn(content::RenderFrameHost& frame,
               base::OnceCallback<void(bool drawn)> done);

}  // namespace luzarix::control

#endif  // LUZARIX_BROWSER_CONTROL_DRAWN_DOCUMENT_H_
