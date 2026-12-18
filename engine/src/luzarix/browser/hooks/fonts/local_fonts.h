// Copyright 2026 The Luzarix Browser Authors
// SPDX-License-Identifier: Apache-2.0

#ifndef LUZARIX_BROWSER_HOOKS_FONTS_LOCAL_FONTS_H_
#define LUZARIX_BROWSER_HOOKS_FONTS_LOCAL_FONTS_H_

#include "third_party/blink/public/mojom/font_access/font_access.mojom.h"

namespace luzarix::hooks {

using LocalFontsCallback =
    blink::mojom::FontAccessManager::EnumerateLocalFontsCallback;

// queryLocalFonts() of a renderer process (row 12): |callback| itself for a
// process that sees the host's fonts; otherwise a callback that removes the
// faces of files the model's device does not have from Chrome's table
// before it answers the page.
LocalFontsCallback ModelLocalFonts(int process_id, LocalFontsCallback callback);

}  // namespace luzarix::hooks

#endif  // LUZARIX_BROWSER_HOOKS_FONTS_LOCAL_FONTS_H_
