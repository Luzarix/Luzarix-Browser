// Copyright 2026 The Luzarix Browser Authors
// SPDX-License-Identifier: Apache-2.0

#ifndef LUZARIX_BROWSER_CONTROL_WHOLE_PAGE_H_
#define LUZARIX_BROWSER_CONTROL_WHOLE_PAGE_H_

#include <string>

#include "base/functional/callback_forward.h"
#include "base/types/expected.h"

class SkBitmap;

namespace content {
class WebContents;
}

namespace luzarix::control {

using WholePageCallback =
    base::OnceCallback<void(base::expected<SkBitmap, std::string>)>;

// A picture of the whole document at the screen's density, drawn from a record
// of what the page paints, frames of other sites included. The window keeps its
// size and the page its scroll position, so the page has nothing to notice.
// Where the page paints nothing the picture is transparent.
void CaptureWholePage(content::WebContents& page, WholePageCallback done);

}  // namespace luzarix::control

#endif  // LUZARIX_BROWSER_CONTROL_WHOLE_PAGE_H_
