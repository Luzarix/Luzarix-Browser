// Copyright 2026 The Luzarix Browser Authors
// SPDX-License-Identifier: Apache-2.0

#ifndef LUZARIX_BROWSER_HOOKS_FONTS_MODEL_FONT_DATA_H_
#define LUZARIX_BROWSER_HOOKS_FONTS_MODEL_FONT_DATA_H_

#include "components/services/font_data/public/mojom/font_data_service.mojom.h"
#include "mojo/public/cpp/bindings/pending_receiver.h"

namespace luzarix::hooks {

// The font data service of a renderer process with a device model (row 12).
// Since Chromium 159 a Windows renderer gets every font through
// font_data_service.mojom.FontDataService: family lookup, the font for a
// character (fallback), the family list and the default typeface. For a
// process whose context has a model's font list, |receiver| is bound to a
// service of that list and true returned; false leaves it to Chrome's own.
bool BindModelFontData(
    int process_id,
    mojo::PendingReceiver<font_data_service::mojom::FontDataService>&
        receiver);

}  // namespace luzarix::hooks

#endif  // LUZARIX_BROWSER_HOOKS_FONTS_MODEL_FONT_DATA_H_
